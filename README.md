# winfix

A Rust CLI (TUI later) that debloats and fixes Windows 11 defaults. Every tweak is reversible.

## Build (cross-compile from macOS)

```sh
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin
cargo xwin build --release --target x86_64-pc-windows-msvc
```

The output is `target/x86_64-pc-windows-msvc/release/winfix.exe`.

## Status

M0: scaffold + cross-compile. No tweaks yet.
