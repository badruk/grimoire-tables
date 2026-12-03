#!/bin/sh
# Install the built package into a fresh Grimoire data root and run tests/headless/tables.qs
# in Grimoire's headless runner. Needs a grimoire-scribe checkout (GRIMOIRE_SRC, default
# ../grimoire-scribe) with `make headless` built. Shots go to $CARGO_TARGET_DIR/shots.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
src=${GRIMOIRE_SRC:-$here/../grimoire-scribe}
out=${CARGO_TARGET_DIR:-$here/target}
bin=$src/build/host/grimoire-headless
id=io.github.badruk.tables

[ -x "$bin" ] || { echo "no $bin: run 'make headless' in $src" >&2; exit 2; }
[ -f "$here/tables.bin" ] || { echo "no tables.bin: run 'make package'" >&2; exit 2; }
mkdir -p "$out"
out=$(cd "$out" && pwd)

root=$out/headless-root
shots=$out/shots
rm -rf "$root" "$shots"
dir=$root/packages/widgets/$id
mkdir -p "$dir" "$shots"
cp "$here/package.yaml" "$here/tables.bin" "$dir/"
sha=$(sha256sum "$here/tables.bin" | cut -d' ' -f1)
cat > "$root/packages/index.json" <<EOF
{
  "version": 1,
  "packages": [
    {"id":"$id","name":"Tables","version":"0.1.0","author":"Davide Barbieri","description":"CODATA physical constants by topic, with search, in English and Italian.","icon":"","path":"packages/widgets/$id/tables.bin","sha":"$sha","installed_at":1,"source_url":""}
  ]
}
EOF

# Classic is picked in the scenario itself; the clock is held still by the script.
cd "$src"
GRIMOIRE_LANG=en TZ=UTC GRIMOIRE_ROOT="$root" GRIMOIRE_SCRIPT="$here/tests/headless/tables.qs" \
  GRIMOIRE_SHOTS="$shots" "$bin"
