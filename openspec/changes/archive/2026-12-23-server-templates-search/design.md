# Design

- 纯函数 `server_template_matches(name, description, code, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配名称、说明或模板码。
- 新增 `template_search: Entity<InputState>`（占位「搜索模板」），Change 事件触发重绘。
- 列表以 `(原始索引, 模板)` 过滤，复制与删除仍使用原索引对应的模板；空状态区分「还没有保存的模板。」与「没有匹配的模板。」。
