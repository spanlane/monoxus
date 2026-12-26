#!/usr/bin/env bash
set -euo pipefail

DIST_DIR="${DX_DIST_DIR:-./dist}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LLMS_FILE="$DIST_DIR/llms.txt"
if [ ! -f "$LLMS_FILE" ] && [ -f "$SCRIPT_DIR/../public/llms.txt" ]; then
  LLMS_FILE="$SCRIPT_DIR/../public/llms.txt"
fi

if [ ! -d "$DIST_DIR" ]; then
  echo "error: export directory '$DIST_DIR' does not exist" >&2
  exit 1
fi

if [ -e "$DIST_DIR/_redirects" ]; then
  echo "error: '$DIST_DIR/_redirects' must not exist (redirects are handled by worker/redirects.ts)" >&2
  exit 1
fi

if [ -e "$DIST_DIR/404/index.html" ] || [ -d "$DIST_DIR/404" ]; then
  echo "error: '$DIST_DIR/404' must not exist (move dist/404/index.html to dist/404.html and remove dist/404)" >&2
  exit 1
fi

REQUIRED_FILES=(
  "index.html"
  "404.html"
  "_headers"
  "llms.txt"
  "search-index.json"
  "sitemap.xml"
  "robots.txt"
  "storybooxus/button/index.html"
)

HTML_ROUTES=(
  "index.html"
  "404.html"
)

STATIC_DOC_ROUTES=(
  "docs/overview/introduction"
  "docs/overview/getting-started"
  "docs/overview/accessibility"
  "docs/guides/styling"
  "docs/guides/composition"
)

for route in "${STATIC_DOC_ROUTES[@]}"; do
  REQUIRED_FILES+=("${route}.md" "${route}/index.html")
  HTML_ROUTES+=("${route}/index.html")
done

if [ ! -f "$LLMS_FILE" ]; then
  echo "error: missing llms.txt to derive component export checks" >&2
  exit 1
fi

expected_comp_mds="$(grep -oE 'docs/components/[a-z0-9_-]+\.md' "$LLMS_FILE" | sort -u)"

component_count=0
while IFS= read -r comp_md; do
  if [ -n "$comp_md" ]; then
    comp_route="${comp_md%.md}"
    REQUIRED_FILES+=("$comp_md" "${comp_route}/index.html")
    HTML_ROUTES+=("${comp_route}/index.html")
    component_count=$((component_count + 1))
  fi
done <<< "$expected_comp_mds"

if [ "$component_count" -eq 0 ]; then
  echo "error: no component markdown entries found in '$LLMS_FILE'" >&2
  exit 1
fi

story_count=0
shopt -s nullglob
for story_html in "$DIST_DIR"/storybooxus/*/index.html; do
  rel="${story_html#"$DIST_DIR"/}"
  HTML_ROUTES+=("$rel")
  story_count=$((story_count + 1))
done
shopt -u nullglob

if [ "$story_count" -lt 139 ]; then
  echo "error: expected at least 139 pre-rendered Storybooxus routes in '$DIST_DIR/storybooxus/*/index.html', found $story_count" >&2
  exit 1
fi

errors=0
shopt -s nullglob
for dist_comp_md in "$DIST_DIR"/docs/components/*.md; do
  rel="${dist_comp_md#"$DIST_DIR"/}"
  if ! grep -Fxq "$rel" <<< "$expected_comp_mds"; then
    echo "error: unexpected orphaned component markdown '$dist_comp_md' not listed in '$LLMS_FILE'" >&2
    errors=1
  fi
done
shopt -u nullglob

for rel in "${REQUIRED_FILES[@]}"; do
  if [ ! -f "$DIST_DIR/$rel" ]; then
    echo "error: missing required export artifact '$DIST_DIR/$rel'" >&2
    errors=1
  fi
done

if [ "$errors" -ne 0 ]; then
  exit 1
fi

for rel in "${HTML_ROUTES[@]}"; do
  html_file="$DIST_DIR/$rel"
  flat_html="$(tr -d '\r\n' < "$html_file")"

  if ! grep -qE '<html[^>]*lang="en"' <<< "$flat_html"; then
    echo "error: '$html_file' is missing <html lang=\"en\">" >&2
    errors=1
  fi

  if ! grep -q '<div id="main">' <<< "$flat_html"; then
    echo "error: '$html_file' is missing <div id=\"main\">" >&2
    errors=1
  elif grep -qE '<div id="main">[[:space:]]*</div>' <<< "$flat_html"; then
    echo "error: '$html_file' has an empty <div id=\"main\"></div> (SSG pre-render missing)" >&2
    errors=1
  fi

  head_html="${flat_html%%</head>*}"
  if ! grep -qE '<link[^>]*rel="stylesheet"[^>]*tailwind-[^"]*\.css|<link[^>]*tailwind-[^"]*\.css[^>]*rel="stylesheet"' <<< "$head_html"; then
    echo "error: '$html_file' is missing static tailwind-*.css stylesheet link in <head>" >&2
    errors=1
  fi
done

check_single_asset() {
  local pattern="$1"
  local label="$2"
  local matches=()
  shopt -s nullglob
  matches=("$DIST_DIR"/assets/$pattern)
  shopt -u nullglob
  if [ "${#matches[@]}" -ne 1 ]; then
    echo "error: expected exactly 1 $label matching '$DIST_DIR/assets/$pattern', found ${#matches[@]}" >&2
    errors=1
  fi
}

check_single_asset "monoxus-site_bg-*.wasm" "hashed WASM binary"
check_single_asset "monoxus-site-*.js" "hashed JS bundle"
check_single_asset "tailwind-*.css" "hashed Tailwind stylesheet"

if [ "$errors" -ne 0 ]; then
  exit 1
fi

echo "check_export: verified ${#REQUIRED_FILES[@]} required artifacts (${#HTML_ROUTES[@]} pre-rendered HTML routes, $component_count components, $story_count stories, 3 unique hashed assets) in '$DIST_DIR'"
