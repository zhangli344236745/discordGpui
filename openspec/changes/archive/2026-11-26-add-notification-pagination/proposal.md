# Proposal

## Why

收件箱一次只取服务端第一页（30 条），更早的提及与私信记录在客户端完全看不到；
用户也没有任何「还有更多」的提示。

## What Changes

- 收件箱底部新增「加载更早的通知」按钮，按当前列表最后一条的服务端 id 作为
  `before` 游标继续请求。
- `NotificationPageDto.has_more` 驱动按钮显隐；加载中防重复点击并显示「加载中…」。
- 增量结果按 id 去重后追加到列表尾部，保留已读/清除状态与现有筛选。

**BREAKING**：无。仅消费后端已有的 `before` / `limit` / `has_more`。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充「客户端通知增量分页」要求。

## Impact

- **代码**：`src/net/api.rs`、`src/app.rs`、`src/ui/chat/inbox_panel.rs`。
- **验证**：`cargo test`、`client-e2e.sh`；服务端不需要改动。
