# Proposal

## Why

服务器只有踢出/封禁，没有 Discord 的成员超时：轻微刷屏只能重罚或人工提醒。

## What Changes

- 成员新增 `timeout_until`、`timeout_reason`、`timeout_by`。
- 新增 `PATCH /servers/{id}/members/{uid}/timeout`，支持 1 分钟–7 天与解除，需要 `KICK_MEMBERS` 且遵守角色层级。
- 超时期间禁止发送频道消息与添加回应，返回 403 并说明剩余时间。
- 成员列表与设置成员页展示禁言状态；成员右键菜单提供 10 分钟/1 小时/1 天/解除。
- 操作写入审计并通过 `MEMBER_UPDATE` 广播。

**BREAKING**：无。新字段与新接口为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：成员超时与发言限制。

## Impact

- **后端**：`models/guild.py`、`schemas/guild_admin.py`、`members.py`、`messages.py`、`guild_admin.py`、Alembic `w1b2c3d4e5f6`。
- **客户端**：Member DTO/模型、成员列表、成员菜单。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e。
