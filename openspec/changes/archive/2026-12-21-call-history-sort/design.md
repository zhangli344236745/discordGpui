# Design

- `CallHistorySort`（Clone, Copy, PartialEq, Eq）：`Recent / Longest`；`label()` 中文标签；`ALL`。
- 纯函数 `sort_call_history(records: &mut [CallRecord], sort)`：
  - Recent：`at` 降序。
  - Longest：`duration_secs` 降序，时长相同按 `at` 降序。
- app 状态 `call_history_sort` 默认 Recent；`set_call_history_sort` 更新并通知；`call_history_visible` 改为返回过滤排序后的 `Vec<CallRecord>`，UI 与 CSV 导出复用。
- 面板在结果筛选 chips 后追加排序 chips（`call-sort-{label}`）。
