#!/usr/bin/env sh
set -eu
mkdir -p target
for scene in overview gallery content team audit settings; do
  cargo run -- "--scene" "$scene" "--snap" "target/void-${scene}.png" "--tree" "target/void-${scene}.json"
done
printf '\nRendered all six scenes in target/.\n'
