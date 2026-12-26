#!/usr/bin/env bash
# Publish web/dist to the gh-pages branch of the origin repository.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WEB="$ROOT/web"
DIST="$WEB/dist"

if [[ ! -f "$DIST/index.html" || ! -f "$DIST/rust_practice_web.wasm" ]]; then
  echo "error: web/dist is missing; run ./web/build.sh first" >&2
  exit 1
fi

REMOTE="${1:-origin}"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

git -C "$ROOT" worktree add --detach "$TMP" gh-pages 2>/dev/null \
  || git -C "$ROOT" worktree add --detach "$TMP" -b gh-pages
rm -rf "$TMP"/*
cp -R "$DIST/." "$TMP/"
git -C "$TMP" add -A
if git -C "$TMP" diff --cached --quiet; then
  echo "No changes to deploy."
else
  git -C "$TMP" -c user.name="rust_practice bot" -c user.email="bot@users.noreply.github.com" \
    commit -m "Deploy rust_practice Web Studio"
  git -C "$TMP" push "$REMOTE" HEAD:gh-pages
fi
git -C "$ROOT" worktree remove --force "$TMP"
echo "Deployed to gh-pages on $REMOTE."
