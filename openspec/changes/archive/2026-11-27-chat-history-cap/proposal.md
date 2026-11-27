# Proposal

## Why

聊天区每帧都会复制整个消息列表，且长会话会无限累积消息；进入数百条后滚动与输入明显变慢。
计划中的「大频道性能」先做低风险、可验证的优化。

## What Changes

- 渲染不再复制消息列表：
  - 新增 `current_messages_slice()`，`messages::render` 与滚动索引定位直接使用切片；
  - 滚动索引计算也不再构造整份 `Vec<Message>`。
- 频道消息常驻上限 600 条：
  - 仅当用户位于底部且追加新消息导致超限时，从最旧开始裁剪；
  - 裁剪后把 `has_more` 置为 true，顶部「加载更早」可重新拉回；
  - 私信没有历史分页，因此不裁剪，避免不可恢复地丢消息。
- 新增裁剪逻辑单元测试。

**BREAKING**：无。上限只影响内存驻留，不影响服务端历史。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-realtime`：长会话渲染与消息驻留上限。

## Impact

- **客户端**：`src/app.rs`、`src/ui/chat/messages.rs`。
- **验证**：`cargo test`、`client-e2e`；大频道滚动体感（后续可继续做完整虚拟滚动）。
