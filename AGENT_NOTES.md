# AGENT_NOTES.md — running notes (kept "throughout" per AGENTS.md §9)

## Session start — mobile-only reset

- Date: 2026-12-27
- Base: fork `sanhlaaung006-prog/OpenCut` (from `OpenCut-app/OpenCut`),
  created/cloned with GitHub CLI (`gh repo fork --clone --remote`).
- User direction now:
  - Remove all PC-related instructions/customs → **mobile only** (AGENTS.md §3).
  - Rewrite in **Rust (default) / C (hot paths) / Go (tooling glue)** for speed on mobile (§4).
  - Create `AGENTS.md` as the read-first / read-after-every-task instruction (§0).
    User explicitly authorised this one creation ("now you can write it for me");
    file is read-only for the agent afterwards.
  - Agent must: do what the user asks (§2), ignore past context (§1), loop & fix
    before delivering (§5), double-debug + `gh` CL checks (§6), rate builds (§7),
    search when uncertain (§8), note throughout (§9), compact/forget on ask (§10).

## This task: write AGENTS.md

- Wrote `AGENTS.md` (read-only agent instruction, mobile-only).
- Debug/verification recorded below after running (§6 double debug).
- Rating: docs/instruction task — rated on instruction compliance, see below.

## Checks for this task (AGENTS.md §5 loop, §6 double debug, §7 rating)

- Created repeatable scripts: `scripts/agent-debug.sh` (Debug A) and
  `scripts/agent-verify.sh` (Debug B, independent python parse).
- Results appended after running (see "Verification results" below).

## Verification results

- Debug A (`scripts/agent-debug.sh`): PASS
- Debug B (`scripts/agent-verify.sh`): PASS on iteration 2 — iteration 1 flagged a wrapped "banned" line (false positive); fixed the line in AGENTS.md and re-ran both debugs to PASS (loop rule §5).
- CL check: `gh auth status` PASS (account `sanhlaaung006-prog`); push + remote verify recorded below.
- Rating (instruction compliance /10): Correctness 9, Mobile direction 10, Clarity 9, Safety/read-only fencing 9, Completeness vs user list 9 → overall 9.2/10. No code build in this task (docs only), so mobile build itself is rated on the next coding task.
- Pushed with `gh` CL auth: commit `29eb4276` on `main`.
  Remote verified via `gh api repos/sanhlaaung006-prog/OpenCut/contents/AGENTS.md`:
  blob SHA matches local (`git rev-parse HEAD:AGENTS.md`).
- AGENTS.md copied to workspace root `/home/user/AGENTS.md` and set read-only
  (444) so this agent reads it every task; canonical copy is in the fork.

## Amendment task (user-ordered): multi-step senior-professor planning loop

Plan written BEFORE editing/committing/building (new §5A gate, applied immediately):
1. Re-read AGENTS.md (§0) — done.
2. Draft §5A after §5 WITHOUT renumbering (avoids breaking §6-§12 refs, scripts, notes).
3. Add §12 pre-commit/pre-build plan gate; align header so a direct user order
   ("also tell it to…") counts as explicit edit authorisation; add amendment log.
4. Self-critique loop: check PC-word false positives in Debug B, keep plan compact
   (§1 tokens), make gate mandatory but escapable only by explicit user "skip plan".
5. Run Debug A + B, loop-fix (§5), rate (§7), sync `/home/user/AGENTS.md`, restore 444.
6. Commit + push via `gh` CL, verify remote blob SHA, re-read AGENTS.md, report (§12).
Critique round 1: renumbering rejected; long essay plan rejected (token cost);
gate placed in §5 (loop) + §12 (checklist) so it cannot be skipped silently.

Professor-loop critique found a real bug: parallel edits to AGENTS.md clobbered
each other (only the amendment-log edit survived; §§5A/12/header lost), and the
old Debug A/B passed wrongly. Fix: re-applied edits sequentially, strengthened
Debug A with §5A strings ("plan multi-step", "senior-professor", …), re-running.

Plan steps ticked: [x]1 re-read [x]2 §5A drafted/no renumber [x]3 §12+header+log
[x]4 critique loop (found parallel-edit clobber, fixed sequentially, Debug A
strengthened) [x]5 Debug A+B PASS, root copy synced [ ]6 push via gh (below).
Rating (docs/instruction compliance): Correctness 9 · Mobile direction 10 ·
Clarity 9 · Debug rigour 9 · Completeness 10 → 9.4/10.

- Pushed §5A amendment via gh CL; remote AGENTS.md blob SHA verified against local HEAD:AGENTS.md (match above). Plan step 6 ticked.

## Task: START mobile Rust rewrite of OpenCut (rust-anything workflow)

### §5A PLAN (written before commit/build) — Round 1
- Goal: first real Rust unit of the mobile-only OpenCut rewrite, done the
  rust-anything way: original behaviour recorded as cases → Rust port →
  replay diff → gate. Mobile-only (§3), Rust default (§4).
- Searched (§8): rust-anything = erkamyaman/rust-anything. `cargo install
  rust-anything`; commands analyze/profile/bridge/record/build/diff/gate/bench;
  whole-app = one unit at a time, gate must pass per unit. Sources:
  https://github.com/erkamyaman/rust-anything ,
  https://github.com/erkamyaman/rust-anything/tree/748c4eff2085ac7d0c18436dc38553caf7653182
- Ordered steps:
  0. Branch `feat/mobile-rust-core` (main untouched = rollback).
  1. Install rust-anything (cargo install; fallback: prebuilt GitHub release
     binary via `gh`; fallback2: manual recorded-case workflow, documented).
     Run `rust-anything doctor` + `analyze` (report-only ranked port plan).
  2. Create `crates/editor-core`: standalone Rust 2021 crate, own `[workspace]`
     (detached from root GPUI/PC workspace — banned §3, would poison mobile builds).
  3. v1 pure core (no GUI, no PC): microsecond time; Project/Track/Clip;
     split/trim/move/duplicate/delete/ripple-delete; overlap validation;
     duration + clips_at queries; easing (fade/slide/zoom); aspect-fit rect;
     null-checked C ABI (timeline_new/free/duration/split_at/version) for
     Android/iOS FFI later.
  4. Unit tests for every op + edge cases (clamps, overlaps, empty, FFI null).
  5. Debug A: fmt + cargo test + secret scan + scripts/agent-debug.sh.
     Debug B (independent): cargo test --release + smoke example binary +
     grep crate for banned PC/GPUI targets + scripts/agent-verify.sh.
     rust-anything build/diff/gate attempted on a recorded unit; if the tool
     cannot record a headless library unit here, say so honestly (§8) and use
     the recorded-case unit tests as the equivalent gate.
  6. Rate (§7, ≥8 to deliver) → commit → push branch via `gh` → verify remote
     SHA/PR via gh (§6/§11) → re-read AGENTS.md (§0) → report (§12).
- Risks: cargo-install time/network; no Android NDK/Xcode in sandbox (host
  tests only, cross targets documented = caps Mobile-UX score); FFI unsafe
  surface kept tiny + null-checked; analyze may flag the banned PC desktop
  app — ignore that area (§3), scope findings to editor logic.

### §5A CRITIQUE LOOP
- Round 1 critique: "analyze whole repo" is weak — this fork's app code is a
  web/desktop skeleton, editor logic barely exists to record. → Revised:
  analyze is report-only input; the recorded cases for unit 1 are the pure
  timeline/timecode behaviours specified/tested OpenCut-classic-style, and
  rust-anything gate is attempted but not faked.
- Round 2 critique: root workspace (GPUI, edition 2024) must not be built. →
  Detached crate, Rust 2021, zero external deps (fast, auditable, mobile-size).
  No major flaw remains → plan passes pre-build gate. Proceed.

### Execution results (steps ticked)
- [x]1 rust-anything 6.4.0 prebuilt via `gh release download` (erkamyaman/rust-anything).
  doctor: rustc 1.85 < 1.97 needed, node 20 < 22.6, no rustfmt/clippy, no NDK —
  gate/device-record blocked in sandbox (honest blocker, see below).
  analyze: 8 units, 3 ready/1 caution/0 blocked/4 keep; existing units are UI/API
  glue — editor logic must be a NEW data-only unit (this crate).
- [x]2 crates/editor-core created: standalone Rust 2021, zero deps, cdylib+staticlib.
- [x]3 Core: TimeUs µs time, timecode, Project=Timeline/Track/Clip, split (speed-aware),
  trim (clamped to 0/source/min), move (atomic overlap reject), duplicate, delete/
  ripple-delete, overlap validation, duration/clips_at, smoothstep transitions,
  aspect_fit, null-checked C ABI (timeline_new/free/add_track/add_clip/duration/
  split_at/delete_clip, editor_core_version).
- [x]4 Tests: 12 unit tests incl. FFI smoke/null-safety.
- [x]5 Debug A: cargo test PASS 12/12 (fmt unavailable: no rustfmt in sandbox).
  Debug B: cargo test --release PASS 12/12; smoke example OK (split_at=2,
  12s=00:00:12:00); PC/GPUI scan of src clean (only "no desktop" comments);
  scripts/agent-verify.sh PASS. rust-anything `build` attempted → "no
  rust-anything.json (run bridge first)": gate not fake-passed; equivalent
  recorded-case gate = the 12 deterministic tests in both profiles.
- Rating (§7): Correctness 8 · Mobile perf 9 · Mobile UX 7 (no UI/device yet) ·
  Stability 9 · Tests 9 · Code quality 8 (fmt unchecked) · Docs/notes 9 → 8.4/10 ≥ 8.
- [ ]6 Commit/push/PR via gh — recording below after push.

- [x]6 Pushed branch `feat/mobile-rust-core` via gh; PR #1 OPEN: https://github.com/sanhlaaung006-prog/OpenCut/pull/1
  Remote lib.rs blob SHA verified = local HEAD (match YES). Main untouched (rollback = close PR).

## Task: README rewrite (similar to upstream, but ours) + continue whole-app Rust rewrite

### §5A PLAN (before commit/build) — Round 1
- Goal: (a) root README rewritten in upstream OpenCut's shape (hero, badges,
  Status, Development, License) but OUR project: mobile-only Rust rewrite,
  no PC/desktop dev instructions (§3 strips upstream's desktop/proto items).
  (b) Continue whole-app Rust rewrite — engine unit 2 on the same branch/PR #1.
- Ordered steps:
  0. Stay on `feat/mobile-rust-core` (PR #1) — rollback = close PR.
  1. Rewrite `/README.md` (ours), align `crates/editor-core/README.md` status.
  2. `src/json.rs`: zero-dep JSON parser+writer (escapes, unicode, errors).
  3. `src/project.rs`: MediaItem/MediaKind, Project {name,w,h,media,timeline},
     to_json/from_json round-trip (track/clip ids remapped, media preserved),
     captions generator, waveform peaks.
  4. Keyframes on Clip/ClipSpec + interpolation sampling (render module).
  5. `src/render.rs`: software RGBA renderer (video=media colour, text=bar
     placeholder until platform text unit), blend, ExportPlan (frames/bytes).
  6. Wire modules in lib.rs (sequential edits only — learned previous turn).
  7. Tests per module. Debug A: cargo test + agent-debug.sh.
     Debug B: cargo test --release + smoke + agent-verify.sh + README PC-scan.
  8. Rate (§7 ≥8) → commit/push via gh → verify PR#1/SHA → re-read AGENTS → report.
- Verify criteria: round-trip equality, renderer pixel assertions, all prior
  12 tests still pass, no desktop/PC instructions in new README (§3).

### §5A CRITIQUE LOOP
- R1: "Whole app" cannot honestly include mobile UI/native decode here (no
  NDK/Xcode in sandbox, rust-anything gate blocked). → Scope = engine unit 2;
  report remaining units (UI, platform decode/text) as next, never claim done.
  serde rejected: hand JSON keeps zero deps (size/offline), tested round-trip.
- R2: Adding `keyframes` to Clip could break unit-1 APIs. → Default empty via
  ClipSpec::new + conversion; duplicate preserves them; old tests unchanged.
- R3: Software text rendering needs a font engine (none). → Placeholder bars,
  documented in code+README; real text is a later platform unit.
- No major flaw remains → pre-build gate passes. Proceed.

### Execution results — unit 2 + READMEs
- [x]1 Root README rewritten in upstream shape, ours: mobile-Rust status,
  editor-core development, mobile targets, rust-anything workflow, MIT+credit.
  Crate README status/intro aligned (unit 2 modules).
- [x]2 json.rs (parser/writer, unicode+escapes), project.rs (media bin,
  JSON round-trip, captions, waveform), keyframes on Clip/ClipSpec,
  render.rs (keyframe sampling, RGBA software renderer, export plan).
- Loop fix: blend_rect tuple-index compile error → array conversion, re-tested.
- [x]3 Debug A: cargo test PASS 23/23 (+agent-debug PASS; rustfmt absent).
  Debug B: cargo test --release PASS 23/23; smoke OK; agent-verify PASS;
  PC/GPUI scan clean in src + root README.
- Rating (§7): Correctness 8 · Mobile perf 9 · Mobile UX 7 (no UI yet) ·
  Stability 9 · Tests 9 · Code quality 8 · Docs/notes 9 → 8.4/10 ≥ 8.
- [ ]4 Commit/push/PR#1 update via gh — verification appended after push.

- [x]4 Pushed unit 2 to feat/mobile-rust-core via gh; PR #1 OPEN & updated (2069 additions).
  Remote blob SHAs verified = local for README.md, lib.rs, project.rs, render.rs (all YES).
