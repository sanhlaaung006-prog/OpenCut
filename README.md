<table width="100%">
  <tr>
    <td align="left" width="120">
      <img src="https://assets.opencut.app/branding/symbol.svg" alt="OpenCut Logo" width="100" />
    </td>
    <td align="right">
      <h1>OpenCut</h1>
      <h3 style="margin-top: -10px;">A free and open source video editor, rewritten in Rust for mobile.</h3>
    </td>
  </tr>
</table>

[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat)](LICENSE)
[![Rust](https://img.shields.io/badge/editor--core-Rust-orange?style=flat)](crates/editor-core)
[![Mobile](https://img.shields.io/badge/target-Android%20%2F%20iOS-blue?style=flat)](#development)
[![Status](https://img.shields.io/badge/status-Rust%20rewrite%20in%20progress-yellow?style=flat)](#status)

## Status

**This fork is rewriting OpenCut from the ground up in Rust — mobile only.**
The original OpenCut project lives at [OpenCut-app/OpenCut](https://github.com/OpenCut-app/OpenCut);
up here, the editor core is being rebuilt piece by piece, proven against
recorded behaviour with [rust-anything](https://github.com/erkamyaman/rust-anything).

Done so far, in [`crates/editor-core`](crates/editor-core):

- **Timeline engine** — microsecond-precision tracks & clips, speed-aware
  split, clamped trim, move, duplicate, ripple-delete, overlap-safe editing
- **Project format** — media bin, JSON save/load, keyframed opacity /
  scale / position animation
- **Headless render** — software RGBA frame renderer and export planning
  (frames & size estimates), ready to be GPU-backed on device
- **Captions & audio helpers** — caption line timing, waveform peaks
- **Mobile FFI** — a small, null-checked C ABI (`cdylib`/`staticlib`) so
  Android and iOS can drive the same Rust core

What's coming:

- Touch-first mobile UI in Rust (timeline, preview, inspector)
- On-device media decode (video/image/audio) behind platform traits
- Real text rendering, GPU compositing and mobile FFmpeg export
- Plugins, headless/batch rendering, and an Editor API

## Development

The editor core is a standalone, zero-dependency Rust crate — the repo-root
workspace is legacy upstream code and is not part of the mobile build.

```sh
cd crates/editor-core
cargo test                                   # unit tests
cargo run --release --example smoke          # end-to-end smoke run
```

Mobile targets (with `rustup` + the Android NDK / Xcode toolchains installed):

```sh
rustup target add aarch64-linux-android aarch64-apple-ios
cargo build --release --target aarch64-linux-android --manifest-path crates/editor-core/Cargo.toml
cargo build --release --target aarch64-apple-ios       --manifest-path crates/editor-core/Cargo.toml
```

Migration workflow, per unit (see `AGENT_NOTES.md` for the running record):

```sh
rust-anything analyze .        # ranked port plan: what to move, in what order
rust-anything bridge . <unit>  # Rust crate + bindings for one unit
rust-anything record <crate>   # record the original's behaviour as cases
# ... write the Rust port ...
rust-anything build <crate>    # build it
rust-anything diff <crate>     # replay: every recorded case must match
rust-anything gate <crate>     # diff + fmt/clippy/tests/unsafe & stub checks
```

> `gate` needs a current Rust toolchain (rustfmt/clippy) and, for on-device
> recording, the Android SDK/NDK. Until those are present, the crate's
> deterministic test suite is the recorded-case gate.

## Agent instructions

This repository is agent-driven. Read [`AGENTS.md`](AGENTS.md) first — it is
**read-only** and mandatory: mobile-only rules, the senior-professor planning
loop before any commit or build, double debug runs, build ratings, and
GitHub-CLI verification. Running notes live in [`AGENT_NOTES.md`](AGENT_NOTES.md).

## Contributing

Open an issue or a pull request on this fork. Follow `AGENTS.md`: plan in
multi-step (critique the plan, then build), run both debug passes, rate the
build, and verify on GitHub with the `gh` CLI.

## License

[MIT](LICENSE) — based on the original [OpenCut](https://github.com/OpenCut-app/OpenCut) project (MIT).
