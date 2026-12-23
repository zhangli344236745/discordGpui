# Design

- 纯函数 `permission_template_matches(name, created_by, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配模板名称或创建者。
- 新增 `permission_template_search: Entity<InputState>`（占位「搜索权限模板」），Change 事件触发重绘。
- 列表以 `(原始索引, 模板)` 过滤，对比、应用、删除仍使用原索引对应的模板 ID；空状态区分「还没有保存的模板。」与「没有匹配的权限模板。」。
