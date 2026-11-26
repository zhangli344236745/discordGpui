# Proposal

## Why

收件箱现在能按来源/服务器/日期筛选，但通知一多（历史提及、私信、好友请求）仍要逐条肉眼找；
缺少按关键词搜索。

## What Changes

- 收件箱头部增加搜索框，按标题与正文做不区分大小写过滤。
- 搜索与服务器、来源、日期分组叠加：计数（未读/共 N 条、来源 chip、组头）都基于搜索结果。
- 有内容时显示「清除」，一键清空输入与过滤词。
- 空结果显示「没有匹配的通知」。

**BREAKING**：无。纯客户端视图状态。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充「客户端收件箱搜索」要求。

## Impact

- **代码**：`src/app.rs`（输入状态、过滤 helper、清除）、`src/ui/chat/inbox_panel.rs`、`README.md`。
- **验证**：`cargo test` 新增匹配单测；`client-e2e.sh` 不回归。
