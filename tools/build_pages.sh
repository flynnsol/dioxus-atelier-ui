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

# Pages has no rewrites, so every gallery route gets its own copy of index.html and a deep link answers 200.
# Pages redirects `/x` to `/x/` for a directory; the router reads both the same. The list comes from the registry.
routes="$(cd "$root" && CARGO_TARGET_DIR="$target" cargo test -p gallery --quiet registry::tests::print_pages_routes \
    -- --ignored --exact --nocapture | sed -n 's#^pages-route: /##p')"
if [ -z "$routes" ]; then
    echo "build_pages: the gallery printed no routes" >&2
    exit 1
fi
while IFS= read -r route; do
    mkdir -p "$out/$route"
    cp "$out/index.html" "$out/$route/index.html"
done <<< "$routes"

# Unknown paths still get 404.html, which boots the app on its not-found page.
cp "$out/index.html" "$out/404.html"
touch "$out/.nojekyll"

echo "Pages site built in $out (serve it under /$base/)"
