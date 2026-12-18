#!/usr/bin/env bash
# Build the Mac app and sign it with a fixed local certificate.
# macOS remembers permissions (Accessibility, Screen Recording) by the app's
# signature. The default ad-hoc signature changes on every build, so the
# permissions stop working; a fixed certificate keeps them.
# If the built app was running, it is restarted.
# Usage: pnpm mac:build
set -euo pipefail

cd "$(dirname "$0")/.."

# rustup puts Rust in ~/.cargo/bin, which may not be on PATH
export PATH="$HOME/.cargo/bin:$PATH"

APP="$PWD/src-tauri/target/release/bundle/macos/pot.app"
BINARY="$APP/Contents/MacOS/pot"
# A self-signed certificate in the login keychain, made once with
# scripts/mac-create-cert.sh. Set MAC_SIGN_IDENTITY to use another one.
IDENTITY="${MAC_SIGN_IDENTITY:-PeiTranslator Local Signing}"

was_running=false
if pgrep -f "$BINARY" >/dev/null; then
    was_running=true
fi

echo "==> Building the app..."
pnpm tauri build --bundles app

if [ ! -d "$APP" ]; then
    echo "Build output not found: $APP" >&2
    exit 1
fi

if security find-identity -p codesigning | grep -qF "\"$IDENTITY\""; then
    echo "==> Signing with \"$IDENTITY\"..."
    codesign --force --sign "$IDENTITY" "$APP"
else
    echo "Warning: certificate \"$IDENTITY\" is not in the keychain." >&2
    echo "The app keeps an ad-hoc signature: macOS permissions stop working after each build." >&2
fi

if [ "$was_running" = true ]; then
    echo "==> Restarting the app..."
    pkill -f "$BINARY" || true
    for _ in $(seq 1 20); do
        pgrep -f "$BINARY" >/dev/null || break
        sleep 0.5
    done
    open "$APP"
fi

echo "Built: $APP"
