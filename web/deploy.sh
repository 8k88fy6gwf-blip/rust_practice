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

if git -C "$ROOT" ls-remote --exit-code --heads "$REMOTE" gh-pages >/dev/null 2>&1; then
  git -C "$ROOT" fetch "$REMOTE" gh-pages
  git -C "$ROOT" worktree add --detach "$TMP" FETCH_HEAD
else
  git -C "$ROOT" worktree add --detach "$TMP" HEAD
  git -C "$TMP" checkout --orphan gh-pages
  git -C "$TMP" rm -rf --cached . >/dev/null 2>&1 || true
fi
find "$TMP" -mindepth 1 -maxdepth 1 ! -name .git -exec rm -rf {} +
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
