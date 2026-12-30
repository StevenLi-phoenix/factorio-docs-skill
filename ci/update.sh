#!/usr/bin/env bash
# Fetches newer docs; if there are any: test, commit, tag, and report the tag to the workflow.
set -euo pipefail
before=$(mktemp -d)
cp data/*.json "$before"
cargo run --locked --quiet -- update --into data
if git diff --quiet -- data; then echo "No new version"; exit 0; fi
# The version and the tag are the Factorio version
new=$(jq -r .application_version data/runtime-api.json)
old=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[0].version')
sed -i "0,/^version = \"$old\"/s//version = \"$new\"/" Cargo.toml
cargo update --workspace --quiet
was=$(jq -r .application_version "$before/runtime-api.json")
changes=$(python3 ci/api_diff.py "$before" data)
{
  sed '/^## /,$d' CHANGELOG.md
  printf '## [%s] - %s\n\n### Changed\n\n' "$new" "$(date -u +%F)"
  printf -- '- Docs updated from Factorio %s to %s.\n\n' "$was" "$new"
  if [ -n "$changes" ]; then printf '%s\n\n' "$changes"; else printf 'No API names were added or removed.\n\n'; fi
  sed -n '/^## /,$p' CHANGELOG.md
} > CHANGELOG.new
mv CHANGELOG.new CHANGELOG.md
cargo test --locked
git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git commit -am "Update docs to Factorio $new"
git tag "$new"
git push --atomic origin HEAD:main "refs/tags/$new"
echo "tag=$new" >> "$GITHUB_OUTPUT"
