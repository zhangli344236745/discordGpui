# Design

- 纯函数 `invite_matches_query(code, inviter, channel, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配邀请码、创建者或频道名。
- 新增 `invite_list_search: Entity<InputState>`（占位「搜索邀请链接」），Change 事件触发重绘。
- 列表以 `(原始索引, 邀请)` 过滤，复制与撤销仍使用原索引对应的邀请码；空状态区分「还没有邀请链接」与「没有匹配的邀请链接」。
