#!/usr/bin/env bash
# Build and sign the Mac app, replace the one in /Applications, and open it.
# Usage: pnpm mac:install
set -euo pipefail

cd "$(dirname "$0")/.."

BUILT="src-tauri/target/release/bundle/macos/pot.app"
TARGET="/Applications/pot.app"
BINARY="$TARGET/Contents/MacOS/pot"

bash scripts/mac-build.sh

if pgrep -f "$BINARY" >/dev/null; then
    echo "==> Quitting the running app..."
    pkill -f "$BINARY" || true
    for _ in $(seq 1 20); do
        pgrep -f "$BINARY" >/dev/null || break
        sleep 0.5
    done
    if pgrep -f "$BINARY" >/dev/null; then
        echo "The app did not quit. Quit it from the menu bar and run again." >&2
        exit 1
    fi
fi

echo "==> Replacing $TARGET..."
rm -rf "$TARGET"
ditto "$BUILT" "$TARGET"

echo "==> Opening the app..."
open "$TARGET"
echo "Done."
