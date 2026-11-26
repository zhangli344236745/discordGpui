# Proposal

## Why

收件箱现在按来源和服务器筛选，但列表仍是一整段；跨天的旧通知和刚到的通知混在一起，
看不出「哪些是今天的新消息」。

## What Changes

- `Notification` 保留服务端 `created_at`，客户端据此计算日期分组。
- 收件箱按「今天 / 昨天 / M月D日 / YYYY年M月D日」分组，组头显示该组条数；
  本地聚合通知没有时间时归入「最近」。
- 分组在服务器/来源筛选之后进行，计数与当前视图一致。
- 不同年份显示完整年月日，避免跨年歧义。

**BREAKING**：无。纯客户端展示，后端字段已存在。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充「客户端收件箱按日期分组」要求。

## Impact

- **代码**：`src/data/models.rs`、`src/app.rs`、`src/net/hydrate.rs`、`src/ui/chat/inbox_panel.rs`。
- **验证**：`cargo test` 新增日期标签单测；`client-e2e.sh` 不回归。
