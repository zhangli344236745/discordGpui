# Design

- 状态 `event_category_filter: Option<EventCategory>` 默认 None。
- 纯函数 `event_matches_category(event: &ServerEvent, category: Option<EventCategory>) -> bool`。
- `visible_events` 先按分类过滤再按状态过滤；`set_event_category_filter` 更新并通知。
- `select_server` 与演示重置清空分类筛选。
- UI `events_panel::render`：在状态 chips 后新增分类 chips 行（`event-category-filter-all` / `event-category-filter-{label}`）；所有状态计数基于分类过滤后的 `server_events`；分类名称用 `i18n::t`（创建表单 chip 同步）。
