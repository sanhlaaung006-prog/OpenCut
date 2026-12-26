# editor-core — CutForge mobile core (unit 1)

Pure-Rust editor core for the mobile-only OpenCut rewrite. No GUI, no
desktop/PC code, no external dependencies — integer microsecond time,
pro-editor operations (split / trim / move / duplicate / delete /
ripple-delete), overlap-safe tracks, JSON project save/load, keyframes,
captions/waveform helpers, a headless software renderer with export
planning, easing/transition math, aspect-fit, and a small null-checked
C ABI (`cdylib`/`staticlib`) for Android/iOS.

## Why standalone?

The repo-root workspace is the legacy PC/GPUI app (banned by `AGENTS.md` §3).
This crate carries its own empty `[workspace]` so mobile builds stay fast
and can never pull desktop code. Re-integrate as a path dependency when the
root workspace is replaced.

## rust-anything (this tooling run)

Installed from the official prebuilt release (`gh release download
erkamyaman/rust-anything`, v6.4.0) — `cargo install rust-anything` also works.
`rust-anything analyze` on this repo reported: 3 packages, 8 units —
3 ready / 1 caution / 0 blocked / 4 keep-in-source-language; the existing
units are UI/API glue ("keep"), and editor logic must be *added as a
data-only unit* — which is this crate. Doctor notes: sandbox rustc 1.85 and
missing rustfmt/clippy/NDK mean rust-anything `gate` (fmt/clippy/1.97+) and
device recording can't run here; the equivalent recorded-case gate used is
the unit-test suite (Debug A/B in `AGENT_NOTES.md`). Next units should be
bridged/recorded with a 1.97+ toolchain + NDK present.

Workflow per unit: `rust-anything analyze` → record original behaviour →
write `src/port.rs`-style Rust → `build` → `diff` (all cases match) → `gate`.

## Build / test (host, for development)

```sh
cargo test            # Debug A (also: cargo test --release = Debug B)
cargo run --example smoke --release
```

## Mobile targets (when NDK/Xcode present)

```sh
rustup target add aarch64-linux-android aarch64-apple-ios
cargo build --release --target aarch64-linux-android   # .so via cdylib
cargo build --release --target aarch64-apple-ios       # .a via staticlib
```

## Status / roadmap

Unit 1: timeline model + ops + FFI surface.
Unit 2 (current): project JSON save/load (zero-dep parser), media bin,
keyframed transform/opacity, captions timing, waveform peaks, headless
RGBA software renderer + export planning (`src/project.rs`, `src/render.rs`,
`src/json.rs`).

Next: touch UI on mobile, media decode behind platform traits, real text
rendering and GPU compositing, mobile FFmpeg export.
