#!/usr/bin/env bash
# Prints the release notes for a tag: its CHANGELOG entries and which file to download.
# A tool fix such as 2.1.28-1 also repeats the entries of 2.1.28.
set -euo pipefail
tag=$1
game=${tag%%-*}
echo "Search the Factorio **$game** modding API offline: runtime and prototype docs in one file, nothing else to install."
echo
awk -v tag="$tag" -v game="$game" '
  /^## / {
    v = $2; gsub(/[][]/, "", v)
    if (v == tag) on = 1
    else if (on && index(v, game "-") != 1 && v != game) exit
    if (on && v != tag) print "## From " v
    next
  }
  on' CHANGELOG.md
cat <<'EOF'

## Download

| System | File |
|---|---|
| Windows | `factorio-docs-x86_64-pc-windows-msvc.exe` |
| macOS, Apple silicon | `factorio-docs-aarch64-apple-darwin` |
| macOS, Intel | `factorio-docs-x86_64-apple-darwin` |
| Linux, x64 | `factorio-docs-x86_64-unknown-linux-musl` |
| Linux, ARM64 | `factorio-docs-aarch64-unknown-linux-musl` |

Then try `factorio-docs search LuaEntity.damage`. The [README](https://github.com/StevenLi-phoenix/factorio-docs-skill#readme) has the rest, including the install as a Claude Code skill.
EOF
