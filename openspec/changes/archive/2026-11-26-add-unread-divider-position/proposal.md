# Proposal

## Why

进入有未读的频道时，客户端会立刻清空未读并滚到最新，用户看不到「上次读到哪里」。未读分隔线
虽然存在，但只在停留期间收到新消息时出现，且位置按条数倒推，加载更早消息后会错位。

## What Changes

- 打开有未读的会话时不再立即标记已读：先滚到未读分隔线，用户滚到底或点「跳到最新」才算读完。
- 未读分隔线优先用「最后已读消息 id」精确定位；私信在首次已读后同样记录 id。
- 打开会话与搜索定位的滚动下标计算纳入「加载更早」按钮、消息分组间距与分隔线本身。
- 右下角浮标改为「N 条未读 · 定位」，一键滚到第一条未读；分隔线胶囊保留「跳到最新」。
- 收到新消息时：在底部则保持已读；正在翻历史或不在该频道则增加未读角标。

**BREAKING**：无。后端契约不变，`CHANNEL_READ`/`DM_READ` 事件已包含 `last_read_message_id`。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充「未读分隔线精确定位与延迟已读」要求。

## Impact

- **代码**：`src/app.rs`（最后已读 id、分隔线位置、滚动定位、延迟已读）、
  `src/net/hydrate.rs`（读取 channel-state 的 `last_read_message_id`）、
  `src/ui/chat/messages.rs`（分隔线/浮标/滚动监听）。
- **验证**：`cargo test` 覆盖分隔线位置；`client-e2e.sh` 不回归。
