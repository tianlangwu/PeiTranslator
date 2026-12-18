#!/usr/bin/env bash
# Build the Mac app, replace the one in /Applications, and open it.
# Usage: pnpm mac:install
set -euo pipefail

cd "$(dirname "$0")/.."

# rustup puts Rust in ~/.cargo/bin, which may not be on PATH
export PATH="$HOME/.cargo/bin:$PATH"

BUILT="src-tauri/target/release/bundle/macos/pot.app"
TARGET="/Applications/pot.app"
BINARY="$TARGET/Contents/MacOS/pot"

echo "==> Building the app..."
pnpm tauri build --bundles app

if [ ! -d "$BUILT" ]; then
    echo "Build output not found: $BUILT" >&2
    exit 1
fi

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
