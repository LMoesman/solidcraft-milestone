#!/bin/sh
# Builds the component, checks and tests the package, and makes dist/save-milestone-<version>.zip.
#
#   ./build.sh            build, unit tests, plugin check, plugin test, zip
#   ./build.sh --no-test  build, plugin check, zip
set -eu
cd "$(dirname "$0")"

# Homebrew's rustup is keg-only: put its cargo and rustc first.
if [ -d /opt/homebrew/opt/rustup/bin ]; then PATH="/opt/homebrew/opt/rustup/bin:$PATH"; fi
PATH="$HOME/.cargo/bin:$PATH"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
command -v "$CLI" >/dev/null 2>&1 || CLI=/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli

PACKAGE=save-milestone
VERSION=$(sed -n 's/^  "version": "\(.*\)",$/\1/p' "$PACKAGE/plugin.json")

if [ "${1:-}" != "--no-test" ]; then
  cargo test --quiet
fi
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/save_milestone.wasm -o "$PACKAGE/$PACKAGE.wasm"

"$CLI" plugin check "$PACKAGE"
if [ "${1:-}" != "--no-test" ]; then
  "$CLI" plugin test "$PACKAGE" --require-cases
fi

# The package without its tests, as Install takes it.
mkdir -p dist
ZIP="dist/$PACKAGE-$VERSION.zip"
rm -f "$ZIP"
(cd "$PACKAGE" && zip -q -X -r "../$ZIP" plugin.json "$PACKAGE.wasm" icons)
"$CLI" plugin check "$ZIP"

echo "$ZIP"
