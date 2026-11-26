# Proposal

## Why

在长频道里往上翻历史后切到别的频道，再回来会被直接带到最新消息，之前的阅读位置丢失，只能重新翻。

## What Changes

- 切换会话前记住当前视口顶部消息；切回且没有未读时恢复该位置。
- 有未读时仍优先显示未读分隔线，不恢复旧位置。
- 右下角在「历史位置且无未读」时显示「回到最新」，一键滚到底并清除记忆。
- 滚到底（手动或点击）自动清除该会话的记忆；位置映射考虑「加载更早」按钮、分组间距与分隔线。

**BREAKING**：无。纯客户端内存状态，不影响后端。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-client-resilience`：补充「会话浏览位置恢复」要求。

## Impact

- **代码**：`src/app.rs`（记忆、恢复、底部清除、子元素→消息下标映射）、
  `src/ui/chat/messages.rs`（回到最新浮标）、`README.md`。
- **验证**：`cargo test` 新增映射单测；`client-e2e.sh` 不回归。
