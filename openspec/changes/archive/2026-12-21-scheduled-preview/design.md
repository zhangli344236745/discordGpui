# Design

- 纯函数 `scheduled_pending_preview(content: &str, attachments: usize, english: bool) -> String`：
  - `text = content.trim()`；
  - 若 `text` 为空：`attachments > 0` → `"{attachments} 个附件"` / `"{attachments} attachments"`；否则 `"（空消息）"` / `"(empty message)"`；
  - 若 `text` 非空：超过 28 字截断加 `…`；
  - 若文本非空且 `attachments > 0`：追加 `" · +{attachments}"`（中文可 `"（另附 {n} 个附件）"`? 统一 ` · +{n}` 简洁双语）。
- schedule_dialog 待发送列表使用该函数替代原 `content.chars().take(28)`。
