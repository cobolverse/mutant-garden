#!/usr/bin/env bash
# End to end: run cobmut on the examples with GnuCOBOL and cutlass, and compare
# which mutants each suite kills with tests/expected. Needs cobc and $CUTLASS
# (path to cutlass.py). UPDATE=1 rewrites the expected files.
set -euo pipefail
cd "$(dirname "$0")/.."
COBMUT=${COBMUT:-target/release/cobmut}
: "${CUTLASS:?set CUTLASS to cutlass.py}"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
status=0
for suite in examples/bank.cut examples/grades.cut; do
  name=$(basename "$suite" .cut)
  "$COBMUT" "$suite" --cutlass "$CUTLASS" -q --json "$work/$name.json" --markdown "$work/$name.md" > "$work/$name.txt"
  python3 -I - "$work/$name.json" > "$work/$name.got" <<'PY'
import json, sys
r = json.load(open(sys.argv[1]))
for p in r["programs"]:
    for m in p["mutants"]:
        print(f'{m["id"]:>3} {m["line"]}:{m["col"]} {m["operator"]:<5} {m["status"]:<8} {m["change"]}')
PY
  if [ -n "${UPDATE:-}" ]; then
    cp "$work/$name.got" "tests/expected/$name.txt"
  elif ! diff -u "tests/expected/$name.txt" "$work/$name.got"; then
    echo "::error::$suite: mutants killed differ from tests/expected/$name.txt"
    status=1
  fi
  head -3 "$work/$name.txt"
  [ -n "${GITHUB_STEP_SUMMARY:-}" ] && cat "$work/$name.md" >> "$GITHUB_STEP_SUMMARY"
done
exit $status
