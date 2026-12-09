#!/bin/sh
# Cloud Run injects PORT. Laravel Rust listens on SERVER_PORT, and only Laravel Cloud fills that in.
set -eu

export SERVER_HOST="${SERVER_HOST:-0.0.0.0}"

if [ -n "${PORT:-}" ]; then
    export SERVER_PORT="$PORT"
else
    export SERVER_PORT="${SERVER_PORT:-8080}"
fi

# Cloud Run sends SIGKILL about 10 seconds after SIGTERM. Exit while in-flight work can finish.
export SERVER_SHUTDOWN_TIMEOUT="${SERVER_SHUTDOWN_TIMEOUT:-8}"

cd /app
exec ./w3rd "$@"
