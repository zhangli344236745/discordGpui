# Proposal

## Why

链接预览卡可以点击，但正文里的纯文本 URL 仍然不可点，用户只能复制。补上这一小步，
同时为「完整消息虚拟滚动」留出独立改造（GPUI `list` 的行构建需要实体上下文，涉及消息行重构）。

## What Changes

- `render_text` 识别 `http://` / `https://`：
  - 遇空白、ASCII/中文标点（，。；！？）】、等）结束；
  - 去掉尾部 `. , ; : ! ? ) ]`；
  - 渲染为链接色 + 下划线，点击调用系统浏览器；
  - 不改变 @提及、`:emoji:` 的解析顺序（URL 优先整体消费）。
- 仅允许 http(s)，沿用 `open_external` 的白名单。
- 新增 `url_at` 单元测试（中英文标点、短前缀拒绝）。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-realtime`：正文链接可点击。

## Impact

- **客户端**：`src/ui/chat/messages.rs`。
- **验证**：`cargo test`、client-e2e。
