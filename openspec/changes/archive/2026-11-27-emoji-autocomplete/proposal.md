# Proposal

## Why

服务器自定义表情可以从面板点选，但输入 `:前缀` 时没有补全；成员需要记住完整名称，容易拼错。

## What Changes

- 输入框变化时解析最后一段 `:前缀`（不含闭合冒号、长度 ≤32），
  从当前服务器表情中取前 8 个匹配名称。
- 输入区上方显示候选浮层：已加载图片显示图标，否则显示 `:name:`。
- 点击候选用 `:name: ` 替换当前前缀片段，并聚焦输入框。
- 前缀消失或已输入闭合冒号时收起候选。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `custom-emojis`：输入补全。

## Impact

- **客户端**：`app.rs`、`ui/chat/composer.rs`。
- **验证**：`cargo test`、client-e2e。
