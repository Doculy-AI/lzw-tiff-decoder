#!/bin/sh
# Runs a command in a digest-pinned Rust image, so every build and test uses the
# same toolchain. Cargo's registry and build output live in .cache (override with
# LZW_BUILD_CACHE). Files the container writes are handed back to the caller's user.
set -eu
IMAGE="rust:1.100.1-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc"
ROOT=$(cd "$(dirname "$0")/.." && pwd)
CACHE="${LZW_BUILD_CACHE:-$ROOT/.cache}"
mkdir -p "$CACHE" "$ROOT/dist"
exec docker run --rm \
  -v "$ROOT:/src" -v "$CACHE:/cache" -w /src \
  -e CARGO_HOME=/cache/cargo -e CARGO_TARGET_DIR=/cache/target \
  -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" \
  "$IMAGE" sh -c '"$@"; status=$?; chown -R "$HOST_UID:$HOST_GID" /src/dist /cache; exit $status' sh "$@"
