# Design

- 服务端申请通知使用 `target_kind=join_request`、`target_id=server_id`；审批结果使用 `target_kind=server`。
- 客户端解析时通过 `remote.servers` 与 `servers` 位置把服务器 ID 映射为下标。
- 新增 `NotificationTarget::Server(index)` 与 `ServerJoinRequests(index)`，并纳入服务器筛选、已读键与静音键。
- 启动水合与实时通知共用同一映射语义。
