# Language Showcase

A small Xcode project used by the Rust edition of LXcode to demonstrate the
editor's Swift, C, C++, and Rust support in one navigator.

Open it with:

```sh
cargo run --manifest-path rust/Cargo.toml -p lxcode-gui -- samples/LanguageShowcase.xcodeproj
```

Each file can be checked with the local toolchain from **Build → Check**. Swift
requires `swiftc`, C and C++ require `clang`/`clang++`, and Rust requires
`rustc` (or `cargo` when the file belongs to a Cargo package).
