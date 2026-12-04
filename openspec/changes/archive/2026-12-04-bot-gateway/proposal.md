# Proposal

## Why

Bot 只能通过 HTTP 主动拉取或发送消息，无法订阅服务器实时事件，Webhook 与事件订阅也替代不了长连接 Bot 的交互场景。

## What Changes

- 新增 `/ws/bot` WebSocket 通道，使用 Bot 安装令牌鉴权。
- 只推送安装所在服务器的事件，并按安装权限与 `intents` 过滤。
- `READY` 返回机器人身份、服务器、权限、事件游标与心跳间隔。
- 支持 `since` 游标补发已落库事件；消息类在线事件不补发。
- `PING`/`PONG` 保活；撤销或轮换令牌时立即摘除对应连接。
- 新增 `MANAGE_SERVER` 应用权限，使角色 / 邀请 / 审核事件可被声明。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：Bot WebSocket Gateway。

## Impact

- **服务端**：`realtime/bot_gateway.py`、`realtime/hub.py`、`api/v1/bots.py`、`main.py`、pytest。
- **客户端**：无接口变化，仅权限标签补充。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
