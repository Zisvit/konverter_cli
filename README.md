# konverter

> Кроссплатформенный терминальный конвертер файлов на Rust + Ratatui: TUI-браузер, очередь задач и CLI.

`konverter` объединяет файловый браузер, выбор формата и очередь конвертаций в одном TUI-интерфейсе. Для простых форматов есть встроенные конвертеры, а для медиа/документов/архивов проект использует внешние инструменты, если они установлены.

## Возможности

- **TUI по умолчанию** — браузер файлов + выбор целевого формата + панель задач.
- **CLI** — `convert`, `list-formats`, `backends`, `detect`.
- **Определение формата** по расширению и magic bytes.
- **Встроенные data-конверсии**: JSON / YAML / TOML / XML / CSV.
- **Внешние backends (опционально)**: FFmpeg, ImageMagick, LibreOffice, Pandoc, 7z/tar/zip, FontForge, Calibre и др.
- **Безопасная запись**: не перезаписывает существующий output без `--force` (CLI) / без переключателя `f` (TUI).

## Быстрый старт

```bash
cargo build
cargo run --                    # TUI
cargo run -- tui /path/to/dir   # TUI в конкретной директории
```

CLI:

```bash
cargo run -- backends
cargo run -- list-formats --available
cargo run -- detect ./input.json
cargo run -- convert ./input.json --to yaml -o ./output.yaml
cargo run -- convert ./input.json --to yaml -o ./output.yaml --force
```

## TUI клавиши

| Клавиша | Действие |
|---|---|
| `q` | Выход |
| `Tab` | Переключить панель (Browser / Formats / Jobs) |
| `↑/↓` | Навигация |
| `Enter` | Открыть директорию |
| `Backspace` | Вверх |
| `Space` | Отметить/снять файл |
| `a` | Отметить/снять все файлы в текущем виде |
| `.` | Показать/скрыть скрытые файлы |
| `/` | Фильтр/поиск |
| `c` | Конвертировать выбранное |
| `f` | Переключить force overwrite |
| `x` | Отменить выбранную задачу |
| `r` | Обновить |
| `o` | Открыть output / текущий элемент |
| `?` | Помощь |

Панель задач показывает статус и время выполнения.

## Примечания

- Поддержка «всех форматов» реализована как практический реестр маршрутов через backends; недоступные внешние инструменты показываются с подсказкой.
- Конвертация архивов — это перепаковка/распаковка (7z/tar/zip в зависимости от инструмента).
- Data-конверсии best-effort (CSV/XML могут быть чувствительны к структуре данных).
- Внешние команды запускаются через argv (без shell-строк).

## Разработка

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Структура

```text
.
├── src/            # cli/main/backends/tui/registry
├── docs/           # планы/спеки
├── Cargo.toml
└── README.md
```
