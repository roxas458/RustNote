# Changelog

## 0.1.0 — 2026-12-24

### Added
- Native Rust editor using egui and Ropey.
- Tabs, UTF-8 file editing, undo/redo, find and replace, line numbers, themes and preferences.
- Experimental continuous virtual scrolling, visible-line editing, line splitting/joining, multiline paste and streamed single-line search.
- Windows portable package and Inno Setup installer with optional Explorer integration.
- Linux x64 package and manual CI.

### Validation
CI run 51602203764 passed Windows and Linux tests, Clippy, release builds and synthetic benchmarks through 100 MiB. Core opening time for 100 MiB: Windows 148.75 ms, Linux 90.01 ms.

### Known limitations
Virtual editing uses individual line controls; cross-line character selection, long-line editing and virtual word wrap are incomplete. Latest virtual editor changes have not been compiled or runtime-tested. Word wrap and replace-all can flatten the document. GUI memory, startup latency and Explorer integration require manual validation. Windows packages are unsigned.
