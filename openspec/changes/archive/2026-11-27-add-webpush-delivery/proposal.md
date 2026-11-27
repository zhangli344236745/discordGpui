# Proposal

## Why

`POST /push/subscribe` 只保存 endpoint/keys，通知产生后从不投递；审计把「离开客户端收不到提醒」
列为 P1 缺口。

## What Changes

- 引入 `pywebpush` 与 VAPID 配置：
  - `PUSH_VAPID_PRIVATE_KEY` / `PUSH_VAPID_PUBLIC_KEY` / `PUSH_VAPID_SUBJECT`
  - 私钥为空时保持只保存端点（`delivery=demo`）
- outbox 在 `NOTIFICATION_CREATE` 提交后异步调用 `push.deliver`，向该用户所有端点发送
  `title/body/kind/target`。
- 404/410 自动删除失效端点；其它错误保留端点并记录日志。
- 订阅接口在启用投递时要求 `p256dh`/`auth` 密钥，并返回 `delivery=webpush`。
- 运维文档补充 VAPID 生成命令与限制说明：GPUI 桌面客户端不注册 WebPush，该能力面向浏览器/中继。

**BREAKING**：无。新增可选配置；未配置时行为与之前一致。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充 WebPush 真实投递。

## Impact

- **后端**：`server/app/services/push.py`、`server/app/realtime/outbox.py`、
  `server/app/api/v1/notifications.py`、`server/app/config.py`、`server/pyproject.toml`、
  `server/tests/test_notifications.py`。
- **文档**：`docs/operations.md`、`.env.production.example`、`README.md`。
- **验证**：`pytest tests/test_notifications.py`、`ruff`、`openspec validate`。
