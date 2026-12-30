#!/usr/bin/env bash
# Publishes dist/* as the release for $TAG.
set -euo pipefail
(cd dist && sha256sum factorio-docs-* > SHA256SUMS)
# Versions that Factorio does not call stable (yet) are pre-releases; update.yml promotes them later
stable=$(curl -fsS --retry 3 https://factorio.com/api/latest-releases | jq -er .stable.headless)
if [ "${TAG%%-*}" = "$stable" ]; then kind=--latest; else kind=--prerelease; fi
bash ci/notes.sh "$TAG" > notes.md
gh release create "$TAG" dist/* --verify-tag "$kind" --title "Factorio $TAG" --notes-file notes.md
