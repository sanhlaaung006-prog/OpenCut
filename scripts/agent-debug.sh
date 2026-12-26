#!/usr/bin/env bash
# Debug A (AGENTS.md §6): automated checks — instructions, secrets, git/gh state.
set -u
cd "$(dirname "$0")/.." || exit 1
fail=0
for s in "READ-ONLY" "Mobile-only" "Rust" "plan multi-step" "senior-professor" "before committing or building" "Multi-step plan" "Double debug" "Rate every build" "Search when uncertain" "Compact / delete conversation" "GitHub CLI" "Completion checklist"; do
  grep -qi "$s" AGENTS.md || { echo "MISSING in AGENTS.md: $s"; fail=1; }
done
# no leaked tokens in agent files
if grep -RInE 'ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}' AGENTS.md AGENT_NOTES.md scripts/ 2>/dev/null; then echo "SECRET FOUND"; fail=1; fi
echo "-- git --"; git status -sb; git log --oneline -1
echo "-- gh CL --"
if command -v gh >/dev/null 2>&1; then gh auth status --hostname github.com 2>&1 | head -3; else echo "gh not on PATH here"; fi
[ $fail -eq 0 ] && echo "DEBUG-A: PASS" || echo "DEBUG-A: FAIL"
exit $fail
