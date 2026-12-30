# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/). Versions are Factorio versions.

## [2.1.28-1] - 2026-12-30

### Added

- Moving tags `stable` and `experimental` that follow Factorio's own channels; experimental versions are pre-releases.

## [2.1.28] - 2026-12-30

### Added

- Prototype docs (data stage): prototypes, types and their properties.
- Global objects and functions, inherited members, `Owner.member` lookup.
- Daily GitHub Actions job that picks up new Factorio versions, tests them and publishes a release.
- `status --auto-update`: the installed tool also fetches newer docs itself, at most once a day.

### Changed

- Rewritten in Rust as a single binary with the docs built in; Python and SQLite are no longer needed.
- Exact names come first, then entries that contain every word.
- Docs updated from Factorio 2.0.76 to 2.1.28.

### Removed

- The Python scripts, the prebuilt SQLite index and the old MCP server.
