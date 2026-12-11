# Konverter TUI — Design Spec

## Summary

`konverter` — кроссплатформенный (Linux/macOS/Windows) файловый конвертер с TUI-интерфейсом на Rust + Ratatui. Поддерживает максимальный охват форматов через гибридную модель: встроенные конвертеры (данные) + адаптеры над внешними инструментами (ffmpeg, ImageMagick, LibreOffice, pandoc, 7z, calibre и др.). Есть миниатюрный встроенный файловый менеджер, очередь задач с прогрессом и CLI-режим для скриптов.

## Goals

- Один бинарник `konverter` с TUI по умолчанию.
- Максимальное покрытие форматов по категориям: изображения, аудио, видео, документы/офис/PDF, таблицы/презентации, архивы, данные, e-books, субтитры, шрифты, 3D (опционально).
- Гибрид: встроенные обработчики + делегирование внешним тулзам, если они установлены.
- Понятная деградация: недоступные бэкенды/маршруты видны, но не ломают приложение; показывается подсказка по установке.
- Кроссплатформенность без shell-специфичного кода.

## Non-goals (v1)

- Полноценный двухпанельный файловый менеджер (только номинальный мини-браузер).
- Гарантия конвертации «абсолютно любой» экзотической пары без соответствующего бэкенда.
- GUI/web-интерфейс.
- Редактирование медиа/документов (только конвертация).
- Кастомные пользовательские командные шаблоны через конфиг (точка расширения, не v1).

## Architecture

### Stack

- Rust stable, `cargo`.
- TUI: `ratatui` + `crossterm`.
- CLI: `clap`.
- Async/workers: `tokio` (процессы, очередь, отмена).
- Сериализация/данные: `serde`, `serde_json`, `serde_yaml`, `toml`, `csv`, `quick-xml`.
- Детект форматов: `infer`, `mime_guess`.
- Утилиты: `walkdir`, `which`, `dirs`, `thiserror`, `anyhow` (или единый error-тип в core).

### Layout

```
src/
  main.rs                 # entrypoint: parse CLI, run TUI or command
  cli.rs                  # clap structs/subcommands
  tui/
    mod.rs
    app.rs                # App state, screen/mode, selection
    ui.rs                 # rendering
    events.rs             # keyboard/mouse events
    file_browser.rs       # miniature directory browser
    jobs.rs               # queue view/progress state
  core/
    mod.rs
    format.rs             # Format, Category, FormatId
    registry.rs           # Registry, ConversionRoute, lookup
    backend.rs            # Backend trait, BackendInfo
    job.rs                # ConversionJob, JobStatus, JobId
    detect.rs             # detect format from path/content
    error.rs              # KonverterError
  backends/
    mod.rs
    ffmpeg.rs             # audio/video/subtitles/gif
    imagemagick.rs        # images
    libreoffice.rs        # office docs/spreadsheets/presentations/pdf
    pandoc.rs             # markup/docs/ebooks (where supported)
    archive.rs            # zip/7z/tar/gz/bz2/xz/zst repack/extract
    data.rs               # built-in json/yaml/toml/xml/csv
    font.rs               # fontforge when available
    ebook.rs              # calibre ebook-convert when available
    generic.rs            # reserved extension point (not user-exposed in v1)
```

## Conversion model

### Format registry

- `Format`: `id` (canonical, e.g. `png`), `extensions`, `category`, `mime_types`.
- `Category`: `Image`, `Audio`, `Video`, `Document`, `Spreadsheet`, `Presentation`, `Archive`, `Data`, `Ebook`, `Subtitle`, `Font`, `Model3D`, `Other`.
- `ConversionRoute`: `from`, `to`, `backend_name`, `notes/requirements`.
- `Registry` aggregates routes declared by backends at startup. Lookup returns:
  - supported routes for a selected input;
  - required backend and whether it is available;
  - reason when unavailable.

### Backend contract

```rust
trait Backend {
    fn name(&self) -> &'static str;
    fn info(&self) -> BackendInfo; // display name, tool names, install hint
    fn available(&self) -> bool;   // checks PATH/tools
    fn supported_routes(&self) -> Vec<ConversionRoute>;
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult>;
}
```

`ConvertContext` provides cancellation token and progress sender. Backends run external tools via `std::process::Command` (no shell). FFmpeg backend may parse progress from stderr for real percentage; others report coarse status.

### Detection

- Primary: file extension (case-insensitive).
- Fallback: `infer` magic bytes; then `mime_guess`.
- Unknown format: show as `Other`; user can still choose a target manually if a generic/explicit route exists, otherwise get a clear "route not found" error.

### Coverage (maximal, tool-dependent)

| Category | Examples | Backend |
|---|---|---|
| Image | png, jpg, jpeg, webp, gif, bmp, tiff, tif, ico, svg, pdf, heic, avif, ppm | ImageMagick (`magick`/`convert`), ffmpeg fallback for some |
| Audio | mp3, wav, flac, ogg, aac, m4a, opus, wma, aiff | FFmpeg |
| Video | mp4, mkv, webm, avi, mov, flv, wmv, m4v, gif | FFmpeg |
| Document | docx, odt, rtf, txt, md, html, pdf, epub | Pandoc / LibreOffice |
| Spreadsheet | xlsx, ods, csv, tsv, pdf | LibreOffice / data backend for csv/tsv |
| Presentation | pptx, odp, pdf | LibreOffice |
| Archive | zip, 7z, tar, gz, tgz, bz2, xz, zst | 7z / zip crate / tar |
| Data | json, yaml, yml, toml, xml, csv | Built-in (Rust) |
| Subtitle | srt, vtt, ass, ssa | FFmpeg / built-in simple conversions |
| Font | ttf, otf, woff, woff2 | fontforge (optional) |
| Ebook | epub, mobi, azw3, fb2 | calibre `ebook-convert` (optional) |
| 3D/Other | obj, stl, ply, gltf, glb etc. | optional external tools if present; otherwise marked unavailable |

The registry is the source of truth for what is *advertised*; availability depends on installed tools. "All formats of all types" is interpreted as: every category above is supported by architecture, with the broadest practical route set per backend and clear unsupported-route reporting for anything else.

## TUI + CLI UX

### TUI (default)

Command: `konverter` or `konverter tui [path]`.

Layout (miniature file manager, nominal):
- Left pane: directory listing for current path. Up/Down navigate, Enter opens dir, Backspace parent dir, Space toggles selection, `a` select all visible files, `.` toggle hidden.
- Right pane: selected file info (name, size, detected format/category) + target format picker (filterable list grouped by category; unavailable routes shown with hint).
- Bottom pane: job queue (source → target, backend, status, progress, last error).

Keys: `q` quit, `Tab` switch pane, `/` filter formats, `c` convert/start, `x` cancel selected job, `r` refresh, `?` help, `o` change output name/path.

Flow: select file(s) → pick target format → default output `<stem>.<target_ext>` in same directory (editable) → enqueue job → worker executes. Multiple selected files enqueue multiple jobs with same target format.

### CLI

- `konverter` — launch TUI.
- `konverter tui [path]` — launch TUI in path.
- `konverter convert <input> --to <fmt> [-o <output>] [--backend <name>]` — non-interactive conversion.
- `konverter list-formats [--category <cat>] [--available]` — list formats/routes.
- `konverter backends` — show backends and availability/install hints.
- `konverter detect <input>` — print detected format.

Exit code 0 on success, non-zero on error; errors printed to stderr.

## Jobs, errors, safety

- `JobStatus`: `Queued`, `Running { progress }`, `Done { output }`, `Failed { error }`, `Canceled`.
- Queue runs with limited parallelism (default 2, configurable).
- One failed job does not stop others.
- Errors are human-readable and actionable (missing input, unknown format, no route, backend missing, tool failed, output exists).
- No shell invocation. Arguments passed as argv to `Command`.
- Output safety: refuse to overwrite without explicit `--force` (CLI) / confirmation (TUI). Write to temp file in target dir then atomic rename where possible.
- Cancellation: kill child process when job canceled.

## Config

Optional config file at the platform config dir (via `dirs` crate), e.g. `~/.config/konverter/config.toml` on Linux:

```toml
parallelism = 2
[tools]
ffmpeg = "ffmpeg"
magick = "magick"
soffice = "soffice"
pandoc = "pandoc"
seven_zip = "7z"
```

Works with defaults when config is absent.

## Testing

- Unit tests: format detection, registry route lookup, data conversions (json/yaml/toml/xml/csv), output path generation, CLI parsing.
- Integration tests: built-in data conversions end-to-end using temp dirs; backend availability/command construction with mocked tool paths.
- External-tool tests: marked `#[ignore]` or gated, run only when tool exists.
- TUI: smoke tests for state transitions (app/file browser/job queue) where practical; manual smoke run.

## Verification (implementation phase)

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -D warnings`
- `cargo test`
- Manual TUI smoke: launch, navigate, convert a built-in data format, convert with an available external backend, verify error on missing backend.

## Risks / notes

- Real "all formats" coverage depends on installed external tools; the app must be explicit about this.
- Some conversions are lossy or unsupported by direction (e.g. pdf -> docx quality varies). Registry can mark route notes; v1 shows note text.
- Windows path/tool behavior must be handled via std/which, not shell.
- Large media conversions should stream progress and support cancel.
