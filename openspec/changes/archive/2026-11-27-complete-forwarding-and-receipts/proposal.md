# Proposal

## Why

审计发现两个“看起来有、实际未闭环”的功能：

1. **消息转发仍是纯本地演示**：客户端 `forward_message` 只往本地列表塞一条消息，不调用任何接口；
   服务端频道转发只有旧版 origin 字段，私信转发直接返回 501。
2. **已读回执未接数据**：消息的 `readers` 从未填充，线上永远只显示「已发送/已送达」，点开
   已读详情为空；后端 `/channels/{id}/read-states` 已有真实数据但客户端从未调用。

## What Changes

- 转发：
  - 客户端在线时调用 `POST /messages/{id}/forward`，由 Gateway 广播目标消息
  - 支持频道消息 → 频道/私信，私信消息 → 频道/私信
  - 服务端 origin 统一为 `{label,is_dm,server,channel}`，私信目标写入 DM 表并通知双方
  - 客户端水合频道/私信消息时解析 `payload.forward_from`，显示「转发自 …」
  - 离线/演示模式保留原本地插入
- 已读回执：
  - `read-states` 返回 `name/color`
  - 客户端打开频道时拉取，按 `last_read_message_id >= 消息 id` 填充自己的消息读者
  - 无读者时回退为「已送达」

**BREAKING**：无。转发响应新增/统一字段；read-states 仅追加字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-realtime`：真实转发、频道已读回执。
- `direct-messaging`：私信转发与来源展示。

## Impact

- **后端**：`server/app/api/v1/messages.py`、`server/tests/test_content.py`。
- **客户端**：`src/net/api.rs`、`src/net/dto.rs`、`src/net/hydrate.rs`、`src/app.rs`、`README.md`。
- **验证**：`pytest tests/test_content.py`、`cargo test`、`client-e2e.sh`。
