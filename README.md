# konverter

Cross-platform terminal file converter (Rust + Ratatui) with a small TUI file browser and a CLI.

It supports common built-in data conversions and can delegate to external tools when they are installed (FFmpeg, ImageMagick, LibreOffice, Pandoc, 7z/tar/zip, FontForge, Calibre).

## Features

- TUI mode (default): miniature file browser + target format picker + jobs panel.
- CLI mode: `convert`, `list-formats`, `backends`, `detect`.
- Format detection by extension, with magic-byte fallback.
- Built-in data conversions: JSON/YAML/TOML/XML/CSV.
- External backends (when available): ffmpeg, imagemagick, libreoffice, pandoc, archive tools, subtitle/font/ebook tools.
- Safe output handling: refuses to overwrite existing output unless `--force` (CLI). TUI refuses overwriting an existing output by default; press `f` to toggle force overwrite.

## Build

```bash
cargo build
```

## Run

TUI:

```bash
cargo run --
# or
cargo run -- tui /path/to/dir
```

CLI examples:

```bash
cargo run -- backends
cargo run -- list-formats --available
cargo run -- detect ./input.json
cargo run -- convert ./input.json --to yaml -o ./output.yaml
cargo run -- convert ./input.json --to yaml -o ./output.yaml --force
```

## TUI keys

- `q` quit
- `Tab` switch pane (Browser / Formats / Jobs)
- `Up/Down` move selection
- `Enter` open directory
- `Backspace` parent directory
- `Space` mark/unmark file
- `a` mark/unmark all files in current view
- `.` toggle hidden files
- `/` filter/search current directory
- `c` convert marked/current file to selected format
- `f` toggle force overwrite
- `x` cancel selected running/queued job
- `r` refresh
- `o` open selected job output / current entry
- `?` help

The Jobs panel shows status and elapsed time for each job.

## Notes

- "All formats" is handled as a maximal practical registry: routes are exposed by backends; unavailable external tools are reported with install hints.
- Archive conversion is repack/extract based (7z/tar/zip depending on tool/format).
- Data conversions are best-effort (some formats like CSV/XML are lossy/shape-sensitive).
- No shell command strings are used; external tools are executed via argv.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```
