#!/usr/bin/env bash
# Debug B (AGENTS.md §6): independent verification, different method than A (python parse).
set -u
cd "$(dirname "$0")/.." || exit 1
python3 - <<'PY'
import pathlib, re, sys
t = pathlib.Path("AGENTS.md").read_text(encoding="utf-8")
heads = re.findall(r"^## (.+)$", t, re.M)
need = ["When to read this file","Priority and past context","Do what the user asks",
"Mobile-only reset","Rewrite language","Loop and fix","Double debug scripts",
"Rate every build","Search when uncertain","Take notes throughout",
"Compact / delete conversation","GitHub / fork workflow","Completion checklist"]
missing = [n for n in need if not any(n.lower() in h.lower() for h in heads)]
banned_as_instructions = [l for l in t.splitlines()
    if re.search(r"(cargo run|build).*(desktop|windows|macos)", l, re.I)
    and not re.search(r"(do not|banned|removed|never|legacy)", l, re.I)]
notes = pathlib.Path("AGENT_NOTES.md").read_text(encoding="utf-8")
print(f"sections found: {len(heads)}; missing: {missing or 'none'}")
print(f"pc-build instructions wrongly present: {banned_as_instructions or 'none'}")
print(f"notes mention mobile-only: {'mobile' in notes.lower()}")
sys.exit(1 if missing or banned_as_instructions else 0)
PY
[ $? -eq 0 ] && echo "DEBUG-B: PASS" || { echo "DEBUG-B: FAIL"; exit 1; }
