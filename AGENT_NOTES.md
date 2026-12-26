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
