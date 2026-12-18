#!/usr/bin/env bash
# Create a free, self-signed code signing certificate in the login keychain.
# Run once per Mac. scripts/mac-build.sh signs the app with it, so macOS keeps
# the app's permissions (Accessibility, Screen Recording) after rebuilds.
# It is only trusted on this Mac: it does not replace an Apple Developer ID.
# Usage: pnpm mac:create-cert
set -euo pipefail

NAME="${MAC_SIGN_IDENTITY:-PeiTranslator Local Signing}"
KEYCHAIN="$HOME/Library/Keychains/login.keychain-db"

if security find-identity -p codesigning | grep -qF "\"$NAME\""; then
    echo "Certificate \"$NAME\" is already in the keychain."
    exit 0
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
chmod 700 "$TMP"

cat >"$TMP/cert.cnf" <<EOF
[ req ]
distinguished_name = dn
x509_extensions = ext
prompt = no
[ dn ]
CN = $NAME
[ ext ]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
subjectKeyIdentifier = hash
EOF

# macOS's own openssl (LibreSSL) writes a .p12 that `security import` reads
OPENSSL=/usr/bin/openssl
PASS="$($OPENSSL rand -hex 16)"

echo "==> Creating certificate \"$NAME\" (valid for 10 years)..."
$OPENSSL req -x509 -newkey rsa:2048 -nodes -days 3650 \
    -keyout "$TMP/key.pem" -out "$TMP/cert.pem" -config "$TMP/cert.cnf" 2>/dev/null
$OPENSSL pkcs12 -export -name "$NAME" \
    -inkey "$TMP/key.pem" -in "$TMP/cert.pem" \
    -out "$TMP/cert.p12" -passout "pass:$PASS"

echo "==> Importing it into the login keychain..."
# -T lets codesign use the key without asking each time
security import "$TMP/cert.p12" -k "$KEYCHAIN" -P "$PASS" -T /usr/bin/codesign

echo "Done. Build with: pnpm mac:build"
