#!/bin/sh
# Prints a game token for the game-server, like admin-server/src/game_token.rs does.
# Only needed if the browser cannot sign tokens itself (old browser without Ed25519 WebCrypto):
# paste the result in "token manuel" of a client.
#
# usage: ./token.sh <name> [private_key.pem]   (default key: ../secrets/jwt_private.pem)
set -eu
name="${1:?usage: $0 <name> [private_key.pem]}"
key="${2:-$(dirname "$0")/../secrets/jwt_private.pem}"
b64url() { openssl base64 -A | tr '+/' '-_' | tr -d '='; }
exp=$(( $(date +%s) + 3600 ))
header=$(printf '{"alg":"EdDSA","typ":"JWT"}' | b64url)
claims=$(printf '{"sub":"test-%s","name":"%s","exp":%s}' "$name" "$name" "$exp" | b64url)
tmp=$(mktemp)
printf '%s.%s' "$header" "$claims" > "$tmp"
sig=$(openssl pkeyutl -sign -inkey "$key" -rawin -in "$tmp" | b64url)
rm -f "$tmp"
printf '%s.%s.%s\n' "$header" "$claims" "$sig"
