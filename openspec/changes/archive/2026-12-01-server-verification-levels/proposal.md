# Proposal

## Why

Discord 的服务器验证等级用于阻止新账号/未验证邮箱刷屏；当前服务器没有加入后发言门槛，公开服务器容易被批量账号骚扰。

## What Changes

- 服务器新增 `verification_level`（0 无 / 1 邮箱 / 2 邮箱+5 分钟 / 3 邮箱+10 分钟）。
- 发送频道消息时按等级校验邮箱验证与账号年龄，不满足返回 403 与明确原因。
- 服务器概览新增验证等级选择，修改即时保存，失败回滚。

**BREAKING**：无。新字段 additive，默认 0 不影响现有服务器。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：服务器验证等级与发言门禁。

## Impact

- **后端**：`models/guild.py`、`schemas/guild.py`、`servers.py`、`messages.py`、Alembic `v1a2b3c4d5e6`。
- **客户端**：Server DTO/模型、概览页。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e。
