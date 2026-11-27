# Proposal

## Why

Gateway 断线重连时客户端带 `?since=` 请求补发，但服务端在「游标超过保留窗口」或「积压超过 500」
时只发 READY，不发任何缺口提示；客户端也没有重新拉取会话，导致离线期间的消息永久缺失，
直到手动切走再切回频道。

## What Changes

- READY 增加 `replayed` 与 `gap`：
  - `gap = 携带 since 且未补发`（游标过期或积压超限）。
- 客户端收到 `gap=true` 的 READY 时：
  - 触发结构刷新（会话列表、未读、好友等）；
  - 重新拉取当前频道/私信最近 50 条，与服务端窗口对账：
    - 窗口内的旧副本被替换（可清除已删除消息）；
    - 更早历史与未确认的乐观消息保留；
    - 按 id 排序，空 id 的乐观消息保持在末尾。
- 服务端补测试：游标过期判定（保留窗口内/外/非法值）。

**BREAKING**：无。READY 仅新增字段，旧客户端忽略。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `realtime-gateway`：断线缺口恢复。

## Impact

- **后端**：`realtime/gateway.py`、`tests/test_gateway.py`。
- **客户端**：`app.rs`（READY 处理、最近窗口对账、排序）。
- **验证**：`pytest`、`ruff`、`cargo test`、`client-e2e`。
