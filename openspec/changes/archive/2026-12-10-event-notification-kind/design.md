# Design

- 活动三类通知统一 `kind="event"`。
- 客户端映射为 `NotificationKind::Event`，图标 CalendarDays，标签「活动」。
- 收件箱新增「活动」筛选；旧 `reminder` 数据仍按消息提醒展示。
- 筛选与类型标签统一用 `t()`，补齐英文词条。
