# Proposal

## Why

服务端已有举报创建、服务器举报列表与处置接口，但客户端完全没有入口：用户无法举报消息，
管理员也无法在客户端处理举报。这是审核合规链路的明显缺口。

## What Changes

- 消息菜单新增「举报消息」（仅服务器频道；私信暂不支持）：
  - 弹层填写原因（≥2 字）与补充说明；
  - 提交 `POST /reports`，目标类型 `message`，携带 server_id；
  - 成功后提示「举报已提交」，失败在弹层内提示。
- 服务器设置新增「举报」页（需要 `MANAGE_MESSAGES`）：
  - 待处理 / 全部筛选；
  - 展示目标类型、状态、举报人、次数、原因、详情；
  - 操作：解决、解决并删除消息（仅消息）、驳回、升级；
  - 处置后刷新列表，服务端会通知举报人。
- 私信消息菜单不显示举报入口（服务端只支持频道消息目标）。

**BREAKING**：无。复用已有端点。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-moderation`：举报入口与审核队列。

## Impact

- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/message_menu.rs`、
  `ui/chat/report_dialog.rs`、`ui/server_settings/*`。
- **后端**：无改动（已有接口与测试）。
- **验证**：`pytest tests/test_compliance.py`、`cargo test`、client-e2e。
