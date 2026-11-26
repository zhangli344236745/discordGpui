# Proposal

## Why

配置 Webhook 后，管理员只能复制 URL 到外部用 curl 验证；如果不想暴露 token 或手边没有终端，
就无法确认「频道绑定是否生效」。

## What Changes

- 新增 `POST /servers/{id}/webhooks/{id}/test`（需 MANAGE_SERVER）：
  以该 Webhook 的 Bot 身份向绑定频道发一条示例消息，返回标准消息对象并广播 `MESSAGE_CREATE`。
- 管理页每条 Webhook 增加「测试」按钮；成功后提示并刷新投递统计/最近 5 条历史。
- 测试消息同样计入投递数，正文固定为「这是一条 Webhook 测试消息：配置成功 ✅」。
- 离线模式点击提示「离线模式无法测试 Webhook」。

**BREAKING**：无。新增端点，旧客户端忽略。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充「Webhook 测试投递」要求。

## Impact

- **后端**：`server/app/api/v1/bots.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/api.rs`、`src/app.rs`、`src/ui/server_settings/pages.rs`、`README.md`。
- **验证**：`pytest tests/test_bots.py`、`cargo test`、`client-e2e.sh`。
