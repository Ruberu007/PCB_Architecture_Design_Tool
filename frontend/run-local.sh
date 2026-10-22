#!/bin/sh
# Run existing frontend dependencies without requiring npm on PATH.
set -eu
cd "$(dirname "$0")"
node_bin=$(command -v node || true)
if [ -z "$node_bin" ]; then
    node_bin="$HOME/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node"
fi
if [ ! -x "$node_bin" ]; then
    echo "Node.js is unavailable. Install Node.js and npm, then run npm ci in frontend." >&2
    exit 1
fi
if [ ! -f node_modules/vite/bin/vite.js ]; then
    echo "Frontend dependencies are missing. Run npm ci in frontend with Node.js/npm installed." >&2
    exit 1
fi
exec "$node_bin" node_modules/vite/bin/vite.js --host 127.0.0.1 "$@"
