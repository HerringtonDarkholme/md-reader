#!/bin/sh
# Regenerate tools/syntectdump/expected/<theme index>.txt: syntect's regions for every
# block in tools/syntectdump/blocks, one file per theme (indices match src/highlight).
set -e
cd "$(dirname "$0")"
mkdir -p expected
i=0
for t in "base16-ocean.dark" "base16-ocean.light" "InspiredGitHub" "Solarized (dark)" "Solarized (light)"; do
    ./target/release/syntectdump regions "$t" blocks > "expected/$i.txt"
    i=$((i + 1))
done
wc -l expected/*.txt
