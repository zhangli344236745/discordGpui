# Design

- 纯函数 `parse_reminder_minutes(raw: &str) -> Option<u32>`：trim 后解析 u32，仅接受 1..=10080。
- 预设数组扩展为 `[(5),(10),(60),(120),(1440),(4320)]`，每项宽 96px 由 `flex_wrap` 排成两行。
- 状态：`reminder_custom_input: Entity<InputState>`（占位「自定义分钟（1–10080）」）与 `reminder_notice: Option<String>`；打开/关闭浮层清空提示。
- `create_custom_reminder(window, cx)`：解析失败写「请输入 1–10080 分钟」；成功清空输入与提示后调用 `create_reminder(minutes, cx)`。
- UI 增加输入框 + 「创建」按钮（`reminder-custom-create`）与提示行。
