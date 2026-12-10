# Design

- `EventFilter` 增加 `Going` 与 `CheckedIn`。
- 计数：
  - Going：`event.is_attending("你")`；
  - CheckedIn：`event.checked_in`。
- `visible_events` 按筛选返回；全部仍直接返回。
- 筛选标签统一用 `t(label)`，补齐「即将开始」等英文词条。
