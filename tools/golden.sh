#!/bin/sh
# Compare the hd port against goldens from `leaf --inline`.
# usage: tools/golden.sh [plain|ansi] [name-filter]   (run from the package root)
fmt=${1:-plain}
filter=${2:-}
hd build --release >/dev/null || exit 1
wasm=build/release/md-reader.wasm
out=build/golden
mkdir -p "$out"
pass=0; fail=0; failed=""
for f in tests/corpus/*.md; do
  n=$(basename "$f" .md)
  case "$n" in *"$filter"*) ;; *) continue ;; esac
  for w in 80 40; do
    g=tests/golden/$n.$w.$fmt
    [ -f "$g" ] || continue
    env -u LEAF_THEME -u NO_COLOR -u LEAF_WIDTH -u LEAF_CODE_LINE_NUMBERS XDG_CONFIG_HOME="$PWD/tests/emptycfg" hd --release --cap FsRead=true --cap Env=true "$wasm" -- --inline "$fmt:$w" "$f" > "$out/$n.$w.$fmt" 2>"$out/$n.$w.$fmt.err"
    if cmp -s "$g" "$out/$n.$w.$fmt"; then pass=$((pass+1)); else fail=$((fail+1)); failed="$failed $n.$w"; fi
  done
done
echo "$fmt: $pass passed, $fail failed"
[ -n "$failed" ] && echo "failed:$failed"
[ "$fail" -eq 0 ]
