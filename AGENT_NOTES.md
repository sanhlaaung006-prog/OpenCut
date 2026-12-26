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
