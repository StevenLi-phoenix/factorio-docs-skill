![factorio-docs: API pages ride a conveyor belt into a machine that answers a search](./assets/hero.svg)

# factorio-docs

Look up any class, event, define or prototype field of the Factorio modding API from the terminal, or let your coding agent do it. Answers match the current game version, so an agent stops guessing at functions that were renamed two versions ago. It works offline and follows new Factorio releases by itself.

```console
$ factorio-docs search LuaEntity.damage
[method] LuaEntity:damage(cause?: LuaEntity, damage: float, force: ForceID, source?: LuaEntity, type?: DamageTypeID) -> float
  Damages the entity.
  ...
```

## Install

**As a Claude Code skill** (needs `bash`; on Windows, Git Bash):

```bash
git clone https://github.com/StevenLi-phoenix/factorio-docs-skill ~/.claude/skills/factorio-docs
```

The first use downloads the binary for your system and checks its SHA-256.

**As a command-line tool**: take the file for your system from [Releases](https://github.com/StevenLi-phoenix/factorio-docs-skill/releases/latest) (Windows x64, macOS, Linux; one file, no dependencies), or build it:

```bash
cargo install --git https://github.com/StevenLi-phoenix/factorio-docs-skill
```

## Search

```bash
factorio-docs search space platform damage         # by words; entries with all of them come first
factorio-docs search WaitCondition                 # an exact name is always the first result
factorio-docs search LuaEntity.damage              # one member, inherited ones too
factorio-docs search --parent LuaEntity fluid      # members of a class or prototype, filtered
factorio-docs search --kind event player built     # one kind only
factorio-docs search --exact --verbose WaitCondition
```

| Stage | Kinds |
|---|---|
| Runtime (control) | `class` `method` `attribute` `event` `concept` `define` `global` |
| Prototype (data) | `prototype` `type` `property` |

## Staying current

- A GitHub Actions job checks for a new Factorio version every day. When there is one, it downloads the official API files, runs the tests against them, commits them and publishes a release tagged with the game version, such as `2.1.28`.
- An installed copy does not have to wait for that. `factorio-docs update` fetches newer docs straight from `lua-api.factorio.com`; the skill does this at most once a day. Without a network the built-in docs keep working.
- Downloads go to `~/.cache/factorio-docs`; set `FACTORIO_DOCS_DATA` to move them.

Every release is tagged with its game version. Versions that Factorio still calls experimental are marked as pre-releases, and become the "Latest" release once Factorio declares them stable. Two more tags move along with Factorio's own channels:

| Tag | Points to |
|---|---|
| `stable` | the version Factorio currently calls stable |
| `experimental` | the newest version; the same as `stable` when no newer one is out |

An installed copy follows the newest version, experimental ones included.

## License and credits

The code is under the [MIT license](LICENSE). The API files in `data/` are © Wube Software Ltd., redistributed under [their documentation license](data/LICENSE). This is an unofficial project, not affiliated with Wube.

Planning and direction: Steven Li. Code, tests and banner: Claude Opus 5.6.
