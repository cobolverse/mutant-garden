#!/usr/bin/env bash
# Compile every mutant cobmut makes of the given programs with cobc -fsyntax-only
# and count the ones that don't compile, by operator. A mutant that doesn't
# compile costs a compile and says nothing, so this number should stay small.
#   tools/compile-mutants.sh prog.cbl ...      (COBMUT, COBC override the tools)
set -u
COBMUT=${COBMUT:-target/release/cobmut}
COBC=${COBC:-cobc}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
total=0 bad=0
declare -A opbad opall
for prog in "$@"; do
  # programs cobc rejects as they are tell us nothing
  dir=$(dirname "$prog")
  incs=(-I "$dir"); for d in copy copylib copybooks cpy; do [ -d "$dir/$d" ] && incs+=(-I "$dir/$d"); done
  fmt=(); head -c 4000 "$prog" | grep -qi '>>SOURCE.*FREE' && fmt=(-free)
  "$COBC" -fsyntax-only "${fmt[@]}" "${incs[@]}" "$prog" >/dev/null 2>&1 || { echo "skip (cobc rejects it): $prog"; continue; }
  out="$work/$(basename "$prog")"
  mkdir -p "$out"
  "$COBMUT" --program "$prog" --emit-dir "$out" >/dev/null || continue
  "$COBMUT" --program "$prog" --list | grep '^#' | awk '{print $1, $3}' | sed 's/^#//' > "$work/ops"
  stem=$(basename "$prog"); stem=${stem%.*}; ext=${prog##*.}
  while read -r id op; do
    total=$((total+1)); opall[$op]=$(( ${opall[$op]:-0} + 1 ))
    if ! "$COBC" -fsyntax-only "${fmt[@]}" "${incs[@]}" "$out/$stem.$id.$ext" >"$work/err" 2>&1; then
      bad=$((bad+1)); opbad[$op]=$(( ${opbad[$op]:-0} + 1 ))
      [ -n "${VERBOSE:-}" ] && { echo "== $prog #$id ($op)"; head -3 "$work/err"; }
    fi
  done < "$work/ops"
done
echo "mutants: $total, not compiling: $bad"
for op in "${!opall[@]}"; do printf '  %-6s %5d made, %4d not compiling\n' "$op" "${opall[$op]}" "${opbad[$op]:-0}"; done | sort
# fail when more than MAX_BAD_PERMILLE per thousand don't compile (default 5)
max=${MAX_BAD_PERMILLE:-5}
if [ $((bad * 1000)) -gt $((total * max)) ]; then
  echo "::error::$bad of $total mutants don't compile (more than $max per thousand)"
  exit 1
fi
