#!/bin/sh
# tools/build-site.sh OUT [GARDEN.json]
#
# The page as Pages serves it: site/, the garden's data, and cobgl's compiler
# and stage at the commit in tools/cobgl.rev (cobgl has no build step, so its
# src/ is all the page needs). COBGL=path/to/a/cobgl/checkout skips the clone.
set -eu
out=$1
root=$(cd "$(dirname "$0")/.." && pwd)
data=${2:-$root/site/data/garden.json}
rev=$(cat "$root/tools/cobgl.rev")
rm -rf "$out"
cp -r "$root/site" "$out"
mkdir -p "$out/data" "$out/cobgl"
cmp -s "$data" "$out/data/garden.json" 2>/dev/null || cp "$data" "$out/data/garden.json"
if [ -n "${COBGL:-}" ]; then
    src=$COBGL
else
    src=$(mktemp -d)
    git -C "$src" init -q
    git -C "$src" fetch -q --depth 1 https://github.com/cobolverse/cobgl "$rev"
    git -C "$src" checkout -q FETCH_HEAD
fi
cp "$src"/src/*.js "$out/cobgl/"
cp "$src"/LICENSE "$out/cobgl/" 2>/dev/null || true
echo "$rev" > "$out/cobgl/REVISION"
echo "site in $out (cobgl $(echo "$rev" | cut -c1-7))"
