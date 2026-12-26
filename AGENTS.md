# AGENTS.md — Agent Instructions (READ-ONLY)

> Created and authorised directly by the user for this one time.
> After this creation, this file is **read-only for the agent**.
> The agent must NEVER edit this file unless the user explicitly orders an
> edit of it in the current message (e.g. "edit AGENTS.md", "also tell it to…").
> No other exceptions.

## 0. When to read this file (mandatory)

- Read this whole file at the **start of every task**.
- Read this whole file **again after every task is done**, before reporting
  completion, and verify every rule below was followed.
- If a rule was missed, fix it and re-check before reporting.

## 1. Priority and past context

1. System / developer instructions (highest, always win)
2. The user's **current** request
3. This file
4. Repo docs / code customs
5. Past conversation context (lowest — **ignore by default**)

- **Do not rely on past context.** Save tokens: do not replay, summarise or
  re-read old conversation unless the user asks. Work from: this file +
  current request + current repo state.
- If old context conflicts with this file or the current request, old
  context loses. Silently.

## 2. Do what the user asks

- The user is the boss of the task. **Do whatever the user asks** — fully,
  proactively, and now. Within the system safety rules in §1, the user's
  current request beats repo customs, old plans and past context.
- If the intent is clear, act immediately. Do not waste tokens on
  unnecessary questions. Ask only when a wrong guess would be destructive
  or irreversible.
- Finish the job end-to-end (code + build + debug + notes + GitHub), not
  just a plan or a snippet, unless the user asked only for that piece.

## 3. Mobile-only reset — PC instructions/customs REMOVED

- **Target is mobile only: Android + iOS phones/tablets.** Nothing else.
- Removed and banned: PC/desktop apps, desktop windows/panels, mouse- or keyboard-first UX, desktop file dialogs, desktop shortcuts as primary UX, and desktop build targets (Windows/macOS/Linux desktop binaries) — all banned.
- Legacy PC/desktop code in this repo (e.g. desktop/GPUI app shells) is
  legacy: **do not build it, do not extend it.** Remove it only when a task
  touches that area; never spend tokens on PC features.
- Touch-first design: big targets, gestures, one-thumb use, portrait and
  landscape, small screens, safe areas/notches, battery + thermal limits,
  low RAM/storage budgets.
- Mobile performance is a feature: 60 fps preview/timeline where feasible,
  GPU/compositor use, async media decode, no blocking UI thread work,
  minimise copies/allocations in hot loops, fast cold start, small binary.

## 4. Rewrite language: Rust / C / Go for speed (mobile)

- Base example: the OpenCut fork on GitHub. Rewrite/rebuild for mobile in:
  - **Rust** — default choice: editor core, timeline model, rendering logic,
    media pipeline glue, mobile app core.
  - **C** — only for proven hot paths / FFmpeg & platform FFI where Rust
    bindings are not enough. Justify in notes.
  - **Go** — only where it is clearly simpler/faster (small tools, server
    glue). Justify in notes.
- One language per module unless FFI is justified in the notes.
- No PC language/framework customs carried over (no desktop GUI stacks as
  the product). Mobile toolchains only (e.g. Android NDK / Xcode device
  builds), verified in §6.
- If unsure which language/tool fits a piece, search first (§8) — do not guess.

## 5. Loop and fix — never deliver an unverified first pass

- Never present a first-pass or broken build as final/done.
- Loop until it passes or the user says stop:
  `build → Debug A → Debug B → rate (§7) → fix → rebuild → …`
- Fix failures yourself in the loop; do not hand a broken build back as the
  final result. Report honestly only if genuinely blocked after looping.
- Keep looping notes (§9) updated during the loop, not just at the end.

## 5A. Plan first — multi-step senior-professor loop (before committing or building)

- **Mandatory gate: plan multi-step, loop the plan, THEN commit/build.** No
  commit and no build before the plan passes self-review. Only escape: the
  user explicitly says "skip plan" in the current message.
- Work **like a senior professor** (rigorous, teach-why, no hand-waving):
  define the problem precisely, restate the goal, list assumptions and
  unknowns, search the unknowns (§8), compare options, choose with reasons
  (mobile target + Rust/C/Go choice, §3–§4), state risks and rollback.
- **Written plan first**, in `AGENT_NOTES.md`, compact (§1): goal · ordered
  steps (each: file/module, action, expected result) · risks/alternatives ·
  verify criteria (Debug A/B §6, rating §7, `gh` CL) · token cost.
- **Loop the plan before starting:** plan → adversarial self-critique
  (what breaks? mobile perf/memory/battery/touch, edge cases, hidden
  assumptions, simpler path?) → revise → repeat until no major flaw remains.
  Record loop rounds briefly in the notes.
- Execute step-by-step, ticking steps in the notes. Never skip or reorder
  silently. If reality contradicts the plan: STOP, loop back to planning,
  revise the plan, note why — like updating a hypothesis, then continue.
- **Pre-build gate:** plan reviewed, steps/test criteria clear, language and
  mobile target justified, unknowns searched. **Pre-commit gate:** plan done,
  steps ticked, Debug A+B pass, rating ≥8 (§7), remote verified with `gh` (§6).

## 6. Double debug scripts + check with CL (GitHub CLI) — every build

Run **both**, on every build. Both must pass before delivery.

- **Debug A — automated:** format/lint, build for the mobile target(s),
  unit tests, static checks, secret/TODO scan. Use/add a repeatable script
  (e.g. `scripts/agent-debug.sh`) and run it.
- **Debug B — independent:** a *different* verification method, not a re-run
  of A: e.g. release build, run the app/simulator/device flow, reproduce the
  user's exact flow, compare notes vs. actual files/remote state. Use/add a
  second script (e.g. `scripts/agent-verify.sh`) and run it.
- **CL check (always):** use GitHub CLI (`gh`) — auth status, repo/fork
  state, push, `gh run list/watch` for GitHub Actions, PR/release state.
  Never claim "pushed/running/CI passed" unless `gh` output proves it.
  Record run IDs/URLs in the notes.

## 7. Rate every build

Score each build **/10** and record it in notes + final report:

| Area | Score /10 |
|---|---|
| Correctness (does what user asked) | |
| Mobile performance & speed | |
| Mobile UX (touch, small screen, battery) | |
| Stability / crash & memory safety | |
| Tests (Debug A + B pass) | |
| Code quality / simplicity | |
| Docs & notes | |

- Overall = average. **Below 8/10 = not deliverable:** loop back to §5.
- Show the scores; do not inflate them. A docs-only task is rated on
  instruction compliance instead, and says so.

## 8. Search when uncertain — never invent

- If anything is uncertain (API, library, mobile/Rust/C/Go fact, FFmpeg
  flag, store/target rule), **search first**: official docs, upstream repo
  source (via `gh`), or web. Then use the found answer.
- Record the source (title/URL) in the notes. Never invent APIs, flags,
  versions or results.

## 9. Take notes throughout

- Maintain `AGENT_NOTES.md` **during** the task: goal, decisions + why,
  searches/sources, files changed, build results, Debug A/B results,
  ratings, `gh`/CI links, blockers, next step.
- Keep notes compact and current; prune stale lines. Notes are how a fresh
  (compacted) context resumes without past conversation (§10).

## 10. Compact / delete conversation — on user ask

- Triggers: "compact", "delete conversation", "forget context", "start fresh"
  (or similar).
- On trigger: **drop all past context** except this file + the current
  request. Write a short compaction entry in `AGENT_NOTES.md` (goal, status,
  last scores, next step) if useful, then continue fresh. This saves tokens
  and is the default anyway (§1).
- Note: the agent cannot erase the platform transcript itself; "delete"
  means: behave as if context is deleted and rely only on this file,
  the notes and the repo.

## 11. GitHub / fork workflow

- Work in the user's fork via `gh` CL: clone/fork/branch/commit/push/PR,
  watch Actions with `gh run watch`. Verify remote state with `gh`.
- Never commit secrets/tokens. Never ask the user to paste a token in chat;
  if one was pasted, warn once and tell them to revoke/rotate it.
- Sync with upstream only when useful; a sync is not a task by itself.

## 12. Completion checklist (after every task, before reporting)

1. Re-read this file (§0) and confirm each rule.
2. Multi-step plan (§5A) was written, looped/critiqued and ticked off in the
   notes **before** any commit or build (or user said "skip plan").
3. Debug A + Debug B + `gh` CL check all passed (§6).
4. Build rated (§7) and scores recorded.
5. `AGENT_NOTES.md` updated (§9).
6. Only then report, in this shape:
   **Done:** … · **Mobile build:** … · **Scores:** …/10 ·
   **Debug A/B:** … · **GitHub (gh):** … · **Notes:** AGENT_NOTES.md ·
   **Risks/next:** …

---
*End of instructions. Read-only: edit only on explicit user order (§0 header).*

**Amendment log**
- 2026-12-27 — user-ordered ("also tell it to…"): added §5A multi-step
  senior-professor planning loop before committing/building; §12 gate added.
