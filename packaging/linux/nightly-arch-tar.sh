#!/usr/bin/env bash
# Stage the docs Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.docs-nightly"
mv "$stage/bin/docs" "$stage/bin/.docs-nightly/docs"
cp "$here/nightly-launcher.sh" "$stage/bin/docs"
chmod 755 "$stage/bin/docs"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
