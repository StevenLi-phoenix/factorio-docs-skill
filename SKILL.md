---
name: factorio-docs
description: 查询 Factorio 的 Lua API 和原型文档。写或改 Factorio Mod、场景脚本、RCON 命令，查类、方法、属性、事件、defines、原型字段，或核对某个 API 在当前版本里是否存在时使用。本地离线搜索，每天自动跟进新版本。
allowed-tools: Bash
---

# Factorio 文档

```!
bash "${CLAUDE_SKILL_DIR}/scripts/factorio-docs" status --auto-update
```

查询用 `scripts/factorio-docs`（在本 skill 目录下；首次运行自动下载对应系统的程序）：

```bash
scripts/factorio-docs search space platform damage            # 按词搜，同时含全部词的排前面
scripts/factorio-docs search WaitCondition                    # 同名条目排第一
scripts/factorio-docs search LuaEntity.damage                 # 直接查成员，继承来的也认
scripts/factorio-docs search --parent LuaEntity fluid         # 某个类或原型的全部成员，可再按词筛
scripts/factorio-docs search --kind event player built        # 只看一类
scripts/factorio-docs search --exact --verbose WaitCondition  # 只看同名条目，全文
```

- 运行时（control 阶段）：`class` `method` `attribute` `event` `concept` `define` `global`
- 原型（data 阶段）：`prototype` `type` `property`
- 默认 15 条、每条截到 200 字；`--top N` 调条数，`--verbose` 看全文
- concept、type 的字段和可选值写在正文里，用 `--verbose` 看全
- 官方文档网页和其他资料的网址在 `references/api_urls.md`
