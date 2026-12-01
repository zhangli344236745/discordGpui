# Proposal

## Why

当前 Bot 只能在单个服务器内创建，没有应用目录、发布、跨服安装与凭据轮换；生态能力与 Discord 差距最大（约 45%）。

## What Changes

- 新增 Bot 应用：开发者创建应用获得 `client_id` 与一次性 `client_secret`，可发布/下架。
- 新增公开应用目录 `GET /apps`，服务器管理员可安装到自己的服务器。
- 安装会添加 Bot 成员并创建安装令牌；重复安装幂等。
- 开发者可查看安装列表，并按服务器轮换 Bot 令牌（旧令牌立即失效）。
- 服务器设置「机器人 / Webhook」页新增应用目录卡片与安装按钮。
- Bot 仍使用 `Authorization: Bot <token>` 调用现有接口。

**BREAKING**：无。新表、新接口与可选 `app_id` 为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：Bot 应用目录、安装与令牌轮换。

## Impact

- **后端**：`models/integration.py`、`bots.py`、Alembic `y1d2e3f4a5b6`。
- **客户端**：DTO/API、服务器设置应用目录。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e。
