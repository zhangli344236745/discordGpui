# Proposal

## Why

收件箱只能按来源类型（提及/私信/频道等）筛选。用户加入多个服务器后，想只看「通话测试」
或「Demo 服务器」的通知，仍要在混排列表里逐条找。

## What Changes

- 收件箱新增服务器筛选行：当通知来自多个服务器时显示「全部服务器 / 服务器名 N」。
- 选中某服务器后，头部未读数、来源筛选条数、列表都只统计该服务器的频道通知；
  私信/好友通知只在「全部服务器」时出现。
- 「全部已读」「清除已读 N」尊重服务器筛选，只处理当前服务器（服务端按 id 批量标记，
  不会误清其它服务器）。
- 重新打开收件箱时回到「全部服务器」。

**BREAKING**：无。纯客户端视图状态，后端契约不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充「客户端收件箱按服务器筛选」要求。

## Impact

- **代码**：`src/app.rs`、`src/ui/chat/inbox_panel.rs`。
- **验证**：`cargo test` 新增目标匹配单测；`client-e2e.sh` 不回归。
