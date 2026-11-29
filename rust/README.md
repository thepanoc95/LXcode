# LXcode — Rust edition

A from-scratch Rust rewrite of LXcode: an Xcode-style desktop IDE for Linux that
opens real `.xcodeproj` bundles and edits **Swift, C, C++, and Rust** with local
compiler checks.

The user interface is built with [iced](https://iced.rs) and styled after
Xcode's dark appearance: graphite toolbar, project navigator, tabbed editor,
file inspector, build console, and status bar. Rendering uses iced's software
(tiny-skia) renderer, so it does not require a GPU.

This rewrite lives beside the original C++/Qt implementation. It does not use,
link to, or derive from Apple code or assets, and it is not affiliated with
Apple Inc.

## Build and run

Rust 1.85+ is required (developed with 1.100).

```sh
cd rust
cargo build
cargo test
cargo run -p lxcode-gui -- ../samples/LanguageShowcase.xcodeproj
```

Without an argument the app opens `samples/LanguageShowcase.xcodeproj` when run
from the repository root, then falls back to `TestProject.xcodeproj`.

Linux build dependencies are the usual winit/wayland/X11 runtime libraries
(`libxkbcommon`, `libX11` or a Wayland compositor). The application bundles its
own fonts, so no font configuration is required.

## What the Rust edition does

- **Xcode projects.** A loss-minimizing OpenStep/`project.pbxproj` parser keeps
  key order, unknown keys, and object classes. Groups, file references, native
  targets, sources build phases, and resolved build settings are exposed to the
  navigator and inspector. Missing files are shown in red, as in Xcode.
- **Four languages.** Swift, C, C++, and Rust get dedicated tokenizers (strings,
  comments including nested block comments, attributes, lifetimes, macros,
  numbers, types) and language badges in the navigator. Objective-C/C++ headers
  and Metal files are also recognized.
- **Local checks.** **Build** (or `Ctrl+B`) runs the right local compiler in
  check-only mode for the active file: `swiftc -typecheck`, `clang
  -fsyntax-only`, `clang++ -fsyntax-only`, or `cargo check`/`rustc --emit=metadata`.
  Output is parsed into the Build/Problems console with errors and warnings.
- **Workspace UI.** Xcode-style navigator with language filters and git change
  badges, searchable file list, issue list, tabs with dirty markers, file
  inspector with target membership, toolchain detection, and a status bar.
  `Ctrl+S` saves, `Ctrl+O` opens a project or folder by path.

## Layout

| Path | Purpose |
| --- | --- |
| `lxcode-core/src/pbxproj.rs` | OpenStep plist lexer, parser, serializer |
| `lxcode-core/src/project.rs` | Project tree, targets, build settings, folder scanning |
| `lxcode-core/src/language.rs` | Extension/file-type detection, badges, sizes |
| `lxcode-core/src/highlight.rs` | Line tokenizers for C-family, Swift, and Rust |
| `lxcode-core/src/toolchain.rs` | `clang`/`clang++`/`swiftc`/`rustc`/`cargo` discovery and invocations |
| `lxcode-core/src/build.rs` | Check execution, ANSI stripping, output classification |
| `lxcode-core/src/git.rs` | Branch and working-copy status |
| `lxcode-gui/src/app.rs` | State, messages, project/file operations |
| `lxcode-gui/src/editor.rs` | Editor tabs and iced highlighter bridge |
| `lxcode-gui/src/theme.rs` | Xcode dark palette and widget styles |
| `lxcode-gui/src/ui.rs` | Toolbar, navigator, editor, inspector, console |

## Scope

The Rust edition focuses on reading Xcode projects, editing and checking source
files, and the Xcode-like workspace. It does not cross-compile macOS products
(OSXCross remains in the C++ edition), write project files back, sign, manage
devices or simulators, or bundle a debug adapter. The **Build** command is a
per-file syntax/type check, not a full Xcode build.

## Fonts

UI: DejaVu Sans. Editor: JetBrains Mono. Both are redistributed under their
respective permissive licenses; see `lxcode-gui/fonts/`.
