# Design

## Context

Bot 账号是 `users.is_bot`，`bot_tokens` 绑定服务器；已有 `_create_bot_user` 与 `_add_member_everyone`。客户端集成页已展示 Bot 与 Webhook。

## Goals / Non-Goals

**Goals：** 应用可发布、跨服安装、凭据轮换；管理员一键安装。

**Non-Goals：** 标准 OAuth2 授权码/redirect URI、按权限 scope 同意页、应用审核、事件订阅网关。

## Decisions

- **模型**：`bot_applications(owner, bot_user, name, description, color, client_id, secret_hash, published)`；`bot_tokens.app_id` 记录来源。
- **创建**：创建专属 Bot 用户；返回一次性 client_secret；列表中不返回 secret。
- **发布**：开发者 PATCH published；目录只列已发布应用。
- **安装**：需 MANAGE_SERVER；未发布应用仅所有者可装；添加 Bot 成员并创建安装令牌，重复安装幂等。
- **令牌**：安装不返回令牌；所有者可 `POST /apps/{id}/installations/{server_id}/token` 轮换并拿到一次明文，旧令牌撤销。
- **客户端**：集成页加载公开应用；安装成功刷新 Bot 列表；本地记录已安装避免重复点击。
- **安全**：secret/token 只存哈希；明文只在创建/轮换时返回一次。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 非标准 OAuth | 明确为 v1 安装令牌；后续补授权码流程 |
| 安装权限 | MANAGE_SERVER + 发布状态校验 |
| 令牌泄露 | 只存哈希，轮换撤销旧令牌 |
| 客户端无开发者页 | 应用创建暂走 API，管理端后续补 |
