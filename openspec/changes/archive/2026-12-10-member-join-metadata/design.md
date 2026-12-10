# Design

- `joined_rank` 由服务端按 joined_at 升序计算，0 为最早。
- `joined_minutes` 用当前时间与 joined_at 差值取整，负值归 0。
- 成员列表仍按显示名返回，客户端可自行按加入顺序排序。
- 旧客户端忽略新增字段；旧快照默认 0。
