#!/usr/bin/env bash
# Builds the gallery for GitHub Pages, which serves it as a project site under /dioxus-atelier-ui/.
# Usage: tools/build_pages.sh [out-dir]   (default: target/pages). Needs dx 0.7.10 and the wasm32 target.
set -euo pipefail

base=dioxus-atelier-ui
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="$(realpath -m "${1:-$root/target/pages}")"
target="${CARGO_TARGET_DIR:-$root/target}"

# Refuse to empty a directory this script did not make (its marker is .nojekyll).
if [ -d "$out" ] && [ -n "$(ls -A "$out")" ] && [ ! -e "$out/.nojekyll" ]; then
    echo "build_pages: $out is not empty and not a previous Pages build; choose another directory" >&2
    exit 1
fi

# The base path is a flag here, not in Dioxus.toml, so `dx serve` and the browser tests keep serving at /.
(cd "$root/gallery" && CARGO_TARGET_DIR="$target" dx build --web --release --base-path "$base")

rm -rf "$out"
mkdir -p "$out"
cp -R "$target/dx/gallery/release/web/public/." "$out/"

# dx prefixes the URLs it writes but not the font preloads in gallery/index.html; point them at the same files.
sed -i "s#href=\"/assets/#href=\"/$base/assets/#g" "$out/index.html"
if grep -q '"/assets/' "$out/index.html"; then
    echo "build_pages: index.html still has an unprefixed /assets/ URL" >&2
    exit 1
fi

# Pages has no rewrites: it serves 404.html for unknown paths, so a deep link boots the app from it.
cp "$out/index.html" "$out/404.html"
touch "$out/.nojekyll"

echo "Pages site built in $out (serve it under /$base/)"
