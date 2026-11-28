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

# VALUE BYTES, little endian
le() {
    v=$1
    n=$2
    while [ "$n" -gt 0 ]; do
        printf "\\$(printf '%03o' $((v & 255)))"
        v=$((v >> 8))
        n=$((n - 1))
    done
}
# NAME PHASE CLOCK ALERT DONE ROUND TIME LENGTH: a saved timer (src/timer.rs, Timer::encode)
state() {
    dir="$here/build/$1/packages/widgets/$id/state"
    mkdir -p "$dir"
    { le 1 1; le "$2" 1; le "$3" 1; le "$4" 1; le "$5" 4; le "$6" 4; le "$7" 8; le "$8" 8; } > "$dir/runtime.bin"
}
# NAME JSON-VALUES: the widget's settings as Grimoire saves them
settings() {
    dir="$here/build/$1/packages/widgets/$id/state"
    mkdir -p "$dir"
    printf '{"values":{%s}}\n' "$2" > "$dir/settings.json"
}

# the installed layout (Grimoire's docs/FORMAT.md), one data root per script
rm -rf "$here/build"
for name in fresh finished settings stale long autostart frame; do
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
now=$(date +%s)
# focus, running, 2 done, ended long ago
state finished 0 1 0 2 2 1000 1500
settings settings '"focus_minutes":"50","countdown":"seconds"'
# focus, running, 2 done, ending 15 s from now
state stale 0 1 0 2 2 $((now + 15)) 1500
# the fourth focus session, ended long ago: the long break is due
state long 0 1 0 3 3 1000 1500
state frame 0 1 0 3 3 1000 1500
# focus ended 5 s ago with auto-start on: the break is already running
state autostart 0 1 0 0 0 $((now - 5)) 1500
settings autostart '"auto_start":"true","countdown":"seconds"'

scripts=
for s in "$here"/tests/scenarios/*.qs; do
    out="$here/build/$(basename "$s")"
    sed -e "s|@BUILD@|$here/build|g" -e "s|@ID@|$id|g" "$s" > "$out"
    scripts="$scripts $out"
done
cd "$grimoire"
# shellcheck disable=SC2086
python3 -I tests/scenario_runner.py run --build build --no-selftest $scripts
