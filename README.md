# RustNote

A free, cross-platform text editor for Windows, Linux and macOS, built with Rust, egui/eframe, and Ropey.

## Version 0.1.0 (in development)

- Multiple documents and tabs
- Open and save UTF-8 text files
- Undo/redo, find and replace all
- Line numbers, dark/light themes, status bar and keyboard shortcuts
- Automated Windows x64, Linux and macOS build and test workflow

## Build and run

Install a current stable Rust toolchain, then:

```sh
cargo run --release
cargo test --all-targets
```

On Linux install platform development libraries required by eframe and file dialogs.

Windows builds are uploaded as artifacts in [GitHub Actions](https://github.com/roxas458/RustNote/actions).

## Roadmap

Syntax highlighting, LSP, plugins, Git integration, efficient viewport-based editing, incremental Ropey editing, confirmation dialogs for unsaved changes.

MIT licensed. The project is not affiliated with Microsoft or Notepad++.
