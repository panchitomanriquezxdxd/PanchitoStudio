#!/bin/sh
# The sound library (~900 MB) is not kept in this repository: fetch it from the pinned Honeydew commit.
set -eu
cd "$(dirname "$0")/.."
commit=f2d8aa2abf9f1349e364bde1d5abd749578ed321
[ -f sounds/honeydew-sounds.zip.000 ] && exit 0
tmp=$(mktemp -d)
git clone --quiet --filter=blob:none --no-checkout https://github.com/daijro/honeydew "$tmp/honeydew"
git -C "$tmp/honeydew" sparse-checkout set sounds
git -C "$tmp/honeydew" checkout --quiet "$commit"
cp "$tmp"/honeydew/sounds/honeydew-sounds.zip.* sounds/
rm -rf "$tmp"
