#!/usr/bin/env bash
# Fetches newer docs; if there are any: test, commit, tag, and report the tag to the workflow.
set -euo pipefail
cargo run --locked --quiet -- update --into data
if git diff --quiet -- data; then echo "No new version"; exit 0; fi
# The version and the tag are the Factorio version
new=$(jq -r .application_version data/runtime-api.json)
old=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[0].version')
sed -i "0,/^version = \"$old\"/s//version = \"$new\"/" Cargo.toml
cargo update --workspace --quiet
sed -i "0,/^## /s//## [$new] - $(date -u +%F)\n\n- Docs updated to Factorio $new.\n\n## /" CHANGELOG.md
cargo test --locked
git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git commit -am "Update docs to Factorio $new"
git tag "$new"
git push --atomic origin HEAD:main "refs/tags/$new"
echo "tag=$new" >> "$GITHUB_OUTPUT"
