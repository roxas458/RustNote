<div align="center">

# RustNote

**A lightweight, native text editor built with Rust.**

Simple by design. Open source by default.

[![Release](https://img.shields.io/github/v/release/roxas458/RustNote?style=flat-square&color=3979d5)](https://github.com/roxas458/RustNote/releases/latest)
[![License](https://img.shields.io/github/license/roxas458/RustNote?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-native-dea584?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Downloads](https://img.shields.io/github/downloads/roxas458/RustNote/total?style=flat-square)](https://github.com/roxas458/RustNote/releases)

[Download](#download) · [Features](#features) · [Build from source](#build-from-source) · [Report an issue](https://github.com/roxas458/RustNote/issues)

</div>

---

## Overview

RustNote is a free, open-source desktop text editor for everyday writing and plain-text editing. Inspired by the simplicity of traditional notepad applications, it combines a native interface with a Rust-based document model, without requiring a browser runtime.

## Download

**Current release: v0.1.3**

| Platform | Package | Download |
| :--- | :--- | :--- |
| Windows x64 | Installer (.exe) | [Download installer](https://github.com/roxas458/RustNote/releases/download/v0.1.3/RustNote-0.1.3-Windows-x64-Setup.exe) |
| Windows x64 | Portable (.zip) | [Download portable](https://github.com/roxas458/RustNote/releases/download/v0.1.3/RustNote-0.1.3-Windows-x64-Portable.zip) |
| Linux x64 | Archive (.tar.gz) | [Download archive](https://github.com/roxas458/RustNote/releases/download/v0.1.3/RustNote-0.1.3-Linux-x64.tar.gz) |

See [all releases](https://github.com/roxas458/RustNote/releases) for release notes and packages.

### Installation

- **Windows:** Run the installer and follow the instructions. Alternatively, extract the portable archive and launch `rustnote.exe`.
- **Linux:** Extract the archive and launch the `rustnote` executable. System graphics and desktop libraries may be required.

Windows binaries are currently unsigned, so Windows may display a SmartScreen warning.

## What's new in 0.1.3

- Added automatic vertical scrolling while dragging a text selection near the editor viewport edges.
- Added horizontal auto-scrolling when word wrap is disabled.
- Adjusted auto-scroll speed according to pointer distance from the viewport edge.
- Stops auto-scrolling when the mouse button is released.

Windows x64 and Linux x64 CI completed successfully. The project maintainer also manually verified the selection auto-scroll behavior on Windows.

## What's new in 0.1.2

- Native system clipboard integration for copying, cutting and pasting between applications.
- Corrected Save As and Redo keyboard shortcuts.
- Safer file saving through a temporary file before replacing the destination.
- Improved Replace All performance, search selection and tab-state handling.
- Additional Unicode and file-saving regression tests.

Windows and Linux CI passed; the Windows application was also tested by the project maintainer.

## Features

| Editing | Interface |
| :--- | :--- |
| UTF-8 text files | Multi-tab documents |
| Undo and redo | Light and dark themes |
| Find and replace | Line numbers |
| Case-sensitive and whole-word search | Word wrap |
| Unsaved-change confirmation | Cursor position and status bar |
| Keyboard shortcuts | Persistent preferences |

Windows builds also provide optional File Explorer integration and support opening files from command-line arguments.

## Keyboard shortcuts

| Shortcut | Action |
| :--- | :--- |
| Ctrl + N | New document |
| Ctrl + O | Open file |
| Ctrl + S | Save |
| Ctrl + Shift + S | Save as |
| Ctrl + F | Find |
| Ctrl + H | Replace |
| Ctrl + Z | Undo |
| Ctrl + Y | Redo |

## Built with

- [Rust](https://www.rust-lang.org/) — native application and document logic.
- [egui / eframe](https://github.com/emilk/egui) — graphical interface.
- [Ropey](https://github.com/cessen/ropey) — rope-based document storage.
- [rfd](https://github.com/PolyMeilex/rfd) — native file dialogs.
- [Inno Setup](https://jrsoftware.org/isinfo.php) — Windows installer.

The editor uses incremental Ropey updates, bounded undo history and cached editor text. The current interface lays out the full document, so very large files may require substantial memory.

## Build from source

Install the current stable [Rust toolchain](https://rustup.rs/), Git and any required platform development libraries.

```sh
git clone https://github.com/roxas458/RustNote.git
cd RustNote
cargo build --release
```

The executable is available in `target/release/`.

Run directly:

```sh
cargo run --release
```

Run tests:

```sh
cargo test --all-targets
```

Windows and Linux packages are built using manual [GitHub Actions workflows](https://github.com/roxas458/RustNote/actions).

## Contributing

Bug reports, suggestions and pull requests are welcome. Please use [GitHub Issues](https://github.com/roxas458/RustNote/issues) to report problems or propose improvements.

## License

RustNote is distributed under the [MIT License](LICENSE).

RustNote is an independent project and is not affiliated with Microsoft or Notepad++.

---

<div align="center">

**RustNote** — built with Rust, for everyday text editing.

[Releases](https://github.com/roxas458/RustNote/releases) · [Issues](https://github.com/roxas458/RustNote/issues) · [Source code](https://github.com/roxas458/RustNote)

</div>
