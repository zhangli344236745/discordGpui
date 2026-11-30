# Proposal

## Why

文字频道缺少 Discord 的慢速模式：刷屏时只能靠自动审核或人工处理，普通成员可以连续发送。

## What Changes

- 频道新增 `slowmode_seconds`（0–21600），支持关闭、10 秒、1 分钟、5 分钟等预设。
- 发送消息时按「该用户在该频道的最后一条消息」执行窗口限制，返回 429 与 `Retry-After`。
- 拥有 `MANAGE_MESSAGES` 或 `MANAGE_CHANNELS` 的用户不受限制。
- 客户端频道菜单新增慢速模式选项；发送后本地记录冷却，冷却期间阻止再次发送并提示剩余秒数。

**BREAKING**：无。新字段为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `content-tools`：频道慢速模式。

## Impact

- **后端**：`models/channel.py`、`schemas/message.py`、`channels.py`、`messages.py`、Alembic `o1e2f3a4b5c6`。
- **客户端**：频道 DTO/索引、频道菜单、发送守卫。
- **验证**：pytest、ruff、cargo test、client-e2e。
