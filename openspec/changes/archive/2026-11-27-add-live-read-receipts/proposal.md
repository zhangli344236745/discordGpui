# Proposal

## Why

已读回执目前只在打开会话时拉取一次；其它成员随后阅读不会更新，读者列表可能滞后到下次进入。

## What Changes

- 新增 Gateway 事件：
  - `READ_RECEIPT`（server scope）：频道已读位置变化
  - `DM_READ_RECEIPT`（user scope，发给双方）：私信已读位置变化
- 频道标记已读（手动/发消息自动已读）时广播 `READ_RECEIPT`。
- 私信发送/标记已读时向双方广播 `DM_READ_RECEIPT`。
- 客户端仅在当前会话且事件来自他人时刷新回执，避免无谓请求。

**BREAKING**：无。新增事件，旧客户端忽略。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-realtime`：频道回执实时刷新。
- `direct-messaging`：私信回执实时刷新。

## Impact

- **后端**：`events.py`、`channels.py`、`messages.py`、`dms.py`、`test_notifications.py`、`test_dm.py`。
- **客户端**：`src/app.rs`（两个事件处理）。
- **验证**：`pytest`、`cargo test`、`client-e2e.sh`。
