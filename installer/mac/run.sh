#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
app="$PWD/dist/RGB Nexus Studio.app"
bin="$app/Contents/MacOS/RGB Nexus Studio"

# Only restart this checkout's app, and only after a successful build.
pid=$(ps -axo pid=,comm= | awk -v bin="$bin" 'index($0, bin) && substr($0, index($0, bin)) == bin { print $1; exit }')
bash installer/mac/build.sh --local-app
if [[ -n "$pid" && "$(ps -p "$pid" -o comm=)" == "$bin" ]]; then
    kill -TERM "$pid"
    for ((i=0; i<100; i++)); do
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.1
    done
    if kill -0 "$pid" 2>/dev/null; then
        echo "RGB Nexus Studio did not exit." >&2
        exit 1
    fi
fi
open "$app"
