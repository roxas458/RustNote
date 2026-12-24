# RustNote

A lightweight, open-source text editor built with Rust, egui/eframe and Ropey. Windows and Linux builds are provided.

## Version 0.1.0

- Unified text editor with tabs, line numbers and word wrap
- Open and save UTF-8 files, undo/redo, find and replace
- Dark/light themes, keyboard shortcuts and status bar
- Unsaved-change confirmation and persistent preferences
- Windows portable package, installer and optional Explorer integration
- Linux x64 package

## Build and run

```sh
cargo run --release
cargo test --all-targets
```

Manual Windows and Linux builds are available through [GitHub Actions](https://github.com/roxas458/RustNote/actions).

RustNote uses a Ropey document model and cached editor text. The unified editor lays out the full document; very large files can require substantial memory.

MIT licensed. Not affiliated with Microsoft or Notepad++.
