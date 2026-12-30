#!/usr/bin/env bash
# Moves the `stable` and `experimental` tags along with Factorio's own channels.
# A version that becomes stable also stops being a pre-release and gets the "Latest" badge.
set -euo pipefail
releases=$(curl -fsS --retry 3 https://factorio.com/api/latest-releases)
for channel in stable experimental; do
  game=$(jq -er ".$channel.headless" <<< "$releases")
  # newest build of that version: 2.1.28-1 beats 2.1.28
  tag=$(git tag -l "$game" "$game-*" --sort=-v:refname | head -1)
  if [ -z "$tag" ]; then echo "$channel: no release for $game, left alone"; continue; fi
  if [ "$channel" = stable ] && [ "$(gh release view "$tag" --json isPrerelease -q .isPrerelease)" = true ]; then
    gh release edit "$tag" --prerelease=false --latest
    echo "$tag is stable now"
  fi
  commit=$(git rev-parse "$tag^{commit}")
  if [ "$(git rev-parse -q --verify "refs/tags/$channel^{commit}" || true)" = "$commit" ]; then
    echo "$channel: already at $tag"; continue
  fi
  git push -f origin "$commit:refs/tags/$channel"
  echo "$channel -> $tag"
done
