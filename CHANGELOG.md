# Changelog

## 0.1.0 — 2026-12-24

### Features
- Unified native Rust text editor using egui and Ropey.
- Tabs, UTF-8 file editing, undo/redo, find and replace, line numbers, word wrap, themes and preferences.
- Windows portable package and Inno Setup installer with optional Explorer integration.
- Linux x64 package and manual CI.
- Cached editor text, incremental Ropey updates and bounded undo history.

### Validation
Earlier CI run 51602203764 passed Windows and Linux tests, Clippy, release builds and synthetic core benchmarks through 100 MiB. The final unified-editor revision has not been compiled or runtime-tested.

### Known limitations
The experimental virtual editor is disabled in favor of a consistent full-document editor. Large files may require substantial memory for text layout and search. GUI memory and startup latency have not been measured. Windows packages are unsigned.
