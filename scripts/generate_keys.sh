#!/bin/bash

# find script directory
SCRIPTS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
KEYS_DIR="$SCRIPTS_DIR/../keys"

echo "==> Changing directory to keys..."
cd "$KEYS_DIR" || exit 1

echo "==> Generating access token keys..."
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:prime256v1 -out access_priv.pem
openssl pkey -in access_priv.pem -pubout -out access_pub.pem

echo "==> Generating refresh token keys..."
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:prime256v1 -out refresh_priv.pem
openssl pkey -in refresh_priv.pem -pubout -out refresh_pub.pem