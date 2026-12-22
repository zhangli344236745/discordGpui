# Design

- 纯函数 `bot_app_matches_query(name, description, owner, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配名称、描述或开发者名称。
- 新增 `dev_apps_search` 与 `app_review_search: Entity<InputState>`（占位「搜索我的应用」「搜索待审应用」），Change 事件触发重绘；重置会话时清空。
- 列表以 `(原始索引, 应用)` 过滤，送审/下架/分析/通过/拒绝操作仍使用原索引对应的应用 ID。
