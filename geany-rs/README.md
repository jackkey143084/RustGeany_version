# Geany-Rs

A fast and lightweight IDE built with Rust and [egui](https://github.com/emilk/egui).

This is a Rust reimagining of [Geany](https://geany.org/) — a small, self-contained
code editor with the features you reach for every day, without the weight of a full IDE.

## Features

- Pure Rust implementation, cross-platform (Windows, macOS, Linux)
- Tab-based document management with modified indicators
- Syntax highlighting for Rust, C, C++, Python, JavaScript/TypeScript, and more
- Code folding with a clickable gutter
- Bracket matching
- Auto-completion (language keywords + symbols parsed from the buffer)
- Symbol outline sidebar (functions, structs, enums, traits, classes, modules)
- Find & replace with regex, case-sensitivity, and whole-word matching
- Multiple themes: Dark, Light, Monokai, Dracula, Nord, Gruvbox
- Built-in terminal panel (cd, ls, cat, mkdir, touch, rm, echo, …)
- Build & run commands per filetype (F8 build / F9 run)
- Project management with `.geany` project files
- Plugin manager and macro record/playback

## Building

```bash
cd geany-rs
cargo build --release
```

The optimized binary is placed in `geany-rs/target/release/geany-rs`.

## Running

```bash
cargo run --release
```

## Keyboard shortcuts

| Shortcut           | Action                |
|--------------------|-----------------------|
| `Ctrl+N`           | New document          |
| `Ctrl+O`           | Open file             |
| `Ctrl+S`           | Save file             |
| `Ctrl+W`           | Close document        |
| `Ctrl+F`           | Find / replace        |
| `Ctrl+G`           | Go to line            |
| `Ctrl+Space`       | Trigger completion    |
| `Ctrl+Shift+R`     | Start/stop macro      |
| `F8`               | Build                 |
| `F9`               | Run                   |

## Architecture

The codebase is split into focused modules under `src/`:

```
geany-rs/
├── Cargo.toml
├── README.md
└── src/
    ├── lib.rs          # Module declarations + re-exports + VERSION
    ├── main.rs         # Binary entry point (eframe::run_native)
    ├── app.rs          # GeanyApp state + eframe::App impl (all UI rendering)
    ├── menu.rs         # Menu bar, dropdowns, SidebarTab/Menu enums
    ├── document.rs     # Document (open buffer) model
    ├── filetype.rs     # Filetype enum + extension detection
    ├── themes.rs       # Theme + ThemeColors palettes
    ├── syntax.rs       # Per-language keyword/type/builtin tables
    ├── folding.rs      # FoldState: brace-based fold regions + visibility
    ├── brackets.rs     # BracketHighlight: matching bracket finder
    ├── completion.rs   # AutoCompleter + CompletionItem
    ├── symbols.rs      # SymbolParser (outline: fn/struct/enum/...)
    ├── macros.rs       # MacroManager: record/playback
    ├── plugins.rs      # Built-in plugin registry
    ├── find_replace.rs # Find & replace (regex, case, whole-word)
    ├── build_system.rs # Per-language build/run commands + expansion
    ├── terminal.rs     # Built-in terminal emulator
    ├── project.rs      # GeanyProject (.geany load/save)
    ├── file_dialogs.rs # rfd wrappers (open/save/pick folder)
    ├── tests.rs        # Unit tests (logic-only)
    └── example.rs      # Sample buffer loaded on first launch
```

## Technology stack

- **egui** / **eframe** — immediate-mode GUI and native runtime
- **serde** / **serde_json** — serialization for project files
- **rfd** — native file dialogs
- **regex** — find/replace and symbol parsing
- **dirs** / **whoami** — home directory and username for the terminal

## License

GPL-2.0-or-later
