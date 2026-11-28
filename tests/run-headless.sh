#!/bin/sh
# Opens the packed widget in a Grimoire checkout's headless runner (`make headless` there first)
# and runs the scripts in tests/scenarios/. Screenshots: GRIMOIRE/build/shots/pomodoro_*.
# usage: tests/run-headless.sh GRIMOIRE_CHECKOUT
set -eu
grimoire=$(cd "${1:?usage: run-headless.sh GRIMOIRE_CHECKOUT}" && pwd)
here=$(cd "$(dirname "$0")/.." && pwd)
id=$(sed -n 's/^id: *//p' "$here/package.yaml")
sha=$(sed -n 's/^  sha256: *//p' "$here/package.yaml" | head -n 1)
version=$(sed -n 's/^version: *//p' "$here/package.yaml")

# the installed layout (Grimoire's docs/FORMAT.md): fresh, with a phase that has run out, and with
# settings changed
rm -rf "$here/build"
for name in fresh finished settings; do
    root="$here/build/$name"
    dir="$root/packages/widgets/$id"
    mkdir -p "$dir"
    cp "$here/package.yaml" "$here/pomodoro.wasm" "$dir/"
    cat > "$root/packages/index.json" <<JSON
{
  "version": 1,
  "packages": [
    {"id":"$id","name":"Pomodoro","version":"$version","author":"dsimgbed","description":"A focus timer.","icon":"timer","path":"packages/widgets/$id/pomodoro.wasm","sha":"$sha","installed_at":1,"source_url":""}
  ]
}
JSON
done
# a saved timer (src/timer.rs, Timer::encode): focus, running, 2 done, ended long ago
mkdir -p "$here/build/finished/packages/widgets/$id/state"
printf '\001\000\001\000\002\000\000\000\002\000\000\000\350\003\000\000\000\000\000\000\334\005\000\000\000\000\000\000' \
    > "$here/build/finished/packages/widgets/$id/state/runtime.bin"

mkdir -p "$here/build/settings/packages/widgets/$id/state"
echo '{"values":{"focus_minutes":"50","countdown":"seconds"}}' \
    > "$here/build/settings/packages/widgets/$id/state/settings.json"

scripts=
for s in "$here"/tests/scenarios/*.qs; do
    out="$here/build/$(basename "$s")"
    sed -e "s|@BUILD@|$here/build|g" -e "s|@ID@|$id|g" "$s" > "$out"
    scripts="$scripts $out"
done
cd "$grimoire"
# shellcheck disable=SC2086
python3 -I tests/scenario_runner.py run --build build --no-selftest $scripts
