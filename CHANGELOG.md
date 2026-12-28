# Changelog

## 0.1.3 — 2026-12-28

- Add automatic vertical scrolling while dragging a text selection near the viewport edges.
- Add horizontal selection scrolling when word wrap is disabled.
- Scale scrolling speed with pointer distance and stop on mouse release.

### Validation

- Windows x64 and Linux x64 CI completed successfully ([run 52289627670](https://github.com/roxas458/RustNote/actions/runs/52289627670)).
- Published Windows x64 installer, Windows x64 portable ZIP and Linux x64 archive.
- Selection auto-scroll manually verified by the project maintainer on Windows.
- Official release: [v0.1.3](https://github.com/roxas458/RustNote/releases/tag/v0.1.3).

Known limitations: Windows packages are unsigned. The editor uses full-document layout, so very large files may require substantial memory. External concurrent file writes cannot be made fully race-free on every filesystem.

## 0.1.2 — 2026-12-27

- Protect documents against external modifications and cross-tab overwrites.
- Allow saving deleted files again; recheck external changes before replacement.
- Reject non-regular files and directories.
- Persist preferences atomically.
- Deduplicate open files, including startup arguments.
- Isolate tab scrolling and search-field undo shortcuts.
- Offer Save All, Discard or Cancel on exit.
- Correct Unicode whole-word matching and current-line highlighting.
- Add regression tests for external changes, deleted files, Unicode and history.

### Validation

- Windows x64 and Linux x64 CI completed successfully ([run 52123897429](https://github.com/roxas458/RustNote/actions/runs/52123897429)).
- Published Windows installer, Windows portable ZIP and Linux x64 archive.
- Release: [v0.1.2](https://github.com/roxas458/RustNote/releases/tag/v0.1.2).

Known limitations: full-document layout can consume substantial memory for very large files; Windows packages are unsigned. Concurrent writes by external applications cannot be made fully race-free on every filesystem. Concurrent external writes cannot be completely excluded; large-file layout and unsigned packages remain limitations.

## 0.1.1 — 2026-12-27

- Enable native system clipboard integration.
- Fix shifted keyboard shortcut precedence and stale search selection.
- Prevent stale editor widget state after tab removal.
- Avoid silently changing the selected save path.
- Save through a temporary file before replacing the destination.
- Improve Replace All performance and add regression tests.
- Reuse the initial empty tab when opening a file.

### Validation

- Windows and Linux CI passed ([run 52118524250](https://github.com/roxas458/RustNote/actions/runs/52118524250)).
- Windows runtime testing completed successfully according to the project maintainer.
- Windows installer, portable ZIP and Linux archive published in [v0.1.1](https://github.com/roxas458/RustNote/releases/tag/v0.1.1).

Known limitations: full-document layout can consume substantial memory for very large files; Windows packages remain unsigned.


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
