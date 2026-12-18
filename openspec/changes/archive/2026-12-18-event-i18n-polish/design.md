# Design

- 纯函数 `event_attendance_summary(count: usize, attending: bool, hosted: bool, english: bool) -> String`：
  - 中文：`"{count} 人报名"` + attending `" · 你已报名"` + hosted `" · 你发起"`。
  - 英文：`"{count} attending"` + attending `" · You're going"` + hosted `" · Hosted by you"`。
- 表单 stepper 标签传 `crate::i18n::t("开始时间")` / `crate::i18n::t("持续时间")`。
- 报名按钮文本包 `i18n::t`；新增映射 `报名`/`取消报名`/`开始时间`/`持续时间`。
