# Design

- 纯函数 `edit_revision_matches_query(text, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按正文包含匹配。
- 新增 `edit_history_search: Entity<InputState>`（占位「搜索编辑历史」），Change 事件触发重绘。
- 浮层仍按旧 → 新保存并倒序展示，以 `(原始索引, 版本)` 过滤，因此「版本 N」编号保持真实版本号；空状态显示「没有匹配的版本。」。
