#!/usr/bin/env bash
# Build the rust_practice web studio into web/dist.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WEB="$ROOT/web"
WASM_CRATE="$WEB/wasm"
DIST="$WEB/dist"

echo "==> Running native tests for the WASM core"
cargo test --offline --manifest-path "$WASM_CRATE/Cargo.toml"

echo "==> Compiling Rust core to wasm32-unknown-unknown (release)"
cargo build --offline --release --target wasm32-unknown-unknown --manifest-path "$WASM_CRATE/Cargo.toml"

WASM_FILE="$WASM_CRATE/target/wasm32-unknown-unknown/release/rust_practice_web.wasm"
if [[ ! -f "$WASM_FILE" ]]; then
  echo "error: expected WASM artifact at $WASM_FILE" >&2
  exit 1
fi

rm -rf "$DIST"
mkdir -p "$DIST"
cp -R "$WEB/site/." "$DIST/"
cp "$WASM_FILE" "$DIST/rust_practice_web.wasm"

cat > "$DIST/.nojekyll" <<'EOF'
EOF

echo "==> Built $DIST"
find "$DIST" -maxdepth 2 -type f -printf '  %8s  %P\n' | sort -k2
echo
echo "Serve locally with:  python3 -m http.server 8080 --directory $DIST"
