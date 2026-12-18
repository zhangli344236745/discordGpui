# Design

- `Preferences` 增加 `auto_preview_attachments: Option<bool>`；app 字段默认 true，加载偏好覆盖，快照写回，恢复默认设置还原 true。
- `toggle_auto_preview_attachments(cx)` 切换并通知。
- `messages.rs::attachment_card`：仅当 `app.auto_preview_attachments` 为 true 时调用 `ensure_image(preview_url)`；关闭时 inline_preview 走占位图标分支。附件卡片点击打开的预览弹层保持原逻辑（按需加载原图）。
- 设置页「文字与图片」在时间戳开关后新增 toggle_row「自动预览图片附件」与说明；移除过时的“后续版本支持”提示。
