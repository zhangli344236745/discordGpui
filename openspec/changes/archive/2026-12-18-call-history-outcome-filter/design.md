# Design

- `CallOutcomeFilter`（Clone, Copy, PartialEq, Eq）：`All / Connected / Missed / Declined / Cancelled`；`label()` 中文标签；`matches(outcome: &str)` 匹配 CallRecord outcome 字符串。
- app 状态 `call_history_outcome: CallOutcomeFilter` 默认 All；`set_call_history_outcome` 更新并通知；`call_history_visible` 增加 `matches(record.outcome)` 条件。
- `call_history_panel` 在时间范围 chips 后追加结果 chips（`call-outcome-{label}`），标签走 `i18n::t`。
