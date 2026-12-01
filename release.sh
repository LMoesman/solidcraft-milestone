#!/bin/sh
# Publishes the version in save-milestone/plugin.json as a GitHub release, which SolidCraft's update
# check then offers (see "Updates" in the README). Run it on a clean main after raising the version
# in save-milestone/plugin.json and Cargo.toml and committing that:
#
#   ./release.sh
#
# It builds, checks and tests the plugin (build.sh), tags the commit v<version>, pushes main and
# the tag, and uploads dist/save-milestone-<version>.zip as release v<version> with the gh tool.
set -eu
cd "$(dirname "$0")"

VERSION=$(sed -n 's/^  "version": "\(.*\)",$/\1/p' save-milestone/plugin.json)
CRATE=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
TAG="v$VERSION"
ZIP="dist/save-milestone-$VERSION.zip"

fail() { echo "release.sh: $*" >&2; exit 1; }
[ -n "$VERSION" ] || fail "no version in save-milestone/plugin.json"
[ "$VERSION" = "$CRATE" ] || fail "plugin.json says $VERSION but Cargo.toml says $CRATE"
[ "$(git rev-parse --abbrev-ref HEAD)" = main ] || fail "not on main"
[ -z "$(git status --porcelain)" ] || fail "commit or put away your changes first"
command -v gh >/dev/null 2>&1 || fail "the gh tool is missing: brew install gh"
if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || git ls-remote --exit-code --tags origin "$TAG" >/dev/null 2>&1; then
  fail "$TAG already exists: raise the version in save-milestone/plugin.json and Cargo.toml"
fi

./build.sh

git tag "$TAG"
git push origin main "$TAG"
gh release create "$TAG" "$ZIP" --title "Save Milestone $VERSION" --generate-notes
echo "Released $TAG"
