# Design

- CSV 表头：server/channel/author/text/target_kind/saved_minutes_ago/time。
- 复用统一 `csv_escape`，换行替换为空格。
- 导出当前 `visible_bookmarks`；空结果提示。
