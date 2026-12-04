# Design

## 连接

`/ws/bot?token=<bot_token>&since=<event_id>&intents=<event,...>`

- 令牌哈希匹配 `bot_tokens`，且未撤销。
- Bot 用户必须是安装服务器成员；应用 scope 需包含 `bot`。
- 每个连接固定订阅一个服务器，不支持 SUBSCRIBE 切换。

## 过滤

- 安装权限为数组时直接使用；`NULL` 回落到 Bot 用户角色权限。
- 事件到权限映射：
  - 消息 / 反应 / 输入中 → `READ_MESSAGE_HISTORY`
  - 频道 / 分类 / 成员 / 服务器 / 日程 → `VIEW_CHANNEL`
  - 角色 / 邀请 / 自动审核 / 审计 → `MANAGE_SERVER`
  - 语音 / 舞台 → `CONNECT`
- `intents` 非空时再与允许事件取交集。

## 投递

- Bot 连接注册到与用户 Gateway 相同的 Hub，带 `event_allow` 集合。
- Hub 的所有下发路径统一检查 `allows(event)`，避免越权。
- 支持 Redis 多实例：连接在各实例本地，事件经 Redis 回放到本地 Hub。

## 补偿

`since` 使用 GatewayEvent 游标补发，最多 500 条；超过或过期返回 `gap=true`。
消息类事件当前走在线广播，不写入 GatewayEvent，因此断线期间不补发。

## 保活与撤销

- 60 秒内无上行消息断开，Bot 需发送 `PING`。
- 撤销 / 轮换令牌时调用 `hub.close_token(token_id)`，立即摘除连接。
