#!/bin/bash
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd -P)"
bin="$root/target/debug/warp-oss"
profile="$root/script/macos/local-terminal.sb"
if [[ ! -x "$bin" ]]; then
    echo "Run script/macos/build-local-terminal from the checkout first." >&2
    exit 1
fi
if [[ ! -x /usr/bin/sandbox-exec || ! -r "$profile" ]]; then
    echo "Local network restrictions are unavailable. Aborting." >&2
    exit 1
fi
unset WARP_API_KEY WARP_SERVER_ROOT_URL WARP_WS_SERVER_URL WARP_SESSION_SHARING_SERVER_URL WARP_DATA_PROFILE
export HOMEBREW_NO_ANALYTICS=1 HOMEBREW_NO_AUTO_UPDATE=1
cd "$HOME"
exec /usr/bin/sandbox-exec -f "$profile" "$bin"
