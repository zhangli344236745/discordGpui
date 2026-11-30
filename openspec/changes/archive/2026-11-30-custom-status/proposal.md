# Proposal

## Why

资料页只有「关于我」与在线状态，缺少 Discord 的自定义状态：用户无法表达当前在做什么（专注、摸鱼、开会），好友与成员也看不到。

## What Changes

- 用户新增 `custom_status`（≤128 字），可通过 `PATCH /users/@me` 设置或清空。
- 好友列表、成员列表、资料卡展示自定义状态；为空时回退原有文案。
- `PRESENCE_UPDATE` 携带 `custom_status`，好友改名/改状态实时更新。
- 账户设置新增输入框，保存时同步服务端并按结果提示。

**BREAKING**：无。新字段为 additive，旧客户端忽略。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-social`：自定义状态设置与展示。

## Impact

- **后端**：`models/user.py`、`schemas/user.py`、`users.py`、`social.py`、`guild_admin.py`、`dm.py`、Alembic `n1c2d3e4f5a6`。
- **客户端**：DTO、模型、水合、成员/好友列表、账户设置。
- **验证**：pytest、ruff、cargo test、client-e2e。
