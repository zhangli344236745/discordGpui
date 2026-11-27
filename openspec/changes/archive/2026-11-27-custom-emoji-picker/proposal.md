# Proposal

## Why

服务器自定义表情已能上传并在消息里用 `:name:` 渲染，但表情选择器只有系统 emoji，
用户只能手打名称，容易拼错。

## What Changes

- 表情选择器新增「服务器表情」区域（编辑器插入模式）：
  - 读取当前服务器已缓存的自定义表情；
  - 已加载图片直接展示 26px 图标，未加载时显示 `:name:` 文本；
  - 点击插入 `:name:` 到输入框并关闭弹层。
- 回应模式（对消息加表情）保持系统 emoji，不混入自定义表情。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `custom-emojis`：选择器入口。

## Impact

- **客户端**：`ui/chat/emoji_picker.rs`、`app.rs`。
- **验证**：`cargo test`、client-e2e。
