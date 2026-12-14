# Design

- 单向记录：只保存「我对好友」的备注，对方不可见。
- 主键 `(user_id, friend_id)`；清除备注时删除记录。
- 接口先校验 `friendships(user_id, friend_id)` 存在，否则 404。
- 备注 trim 后保存，最长 256 字符（Pydantic 校验 422）。
- 写入后 `outbox` 推 `FRIEND_NOTE_UPDATE`（user scope），客户端重新拉取全部备注。
- 客户端 `friend_notes` 以 user_id 为键；资料卡仅在好友且能解析 user_id 时展示。
- 保存失败回滚并显示错误；离线修改保存在本地快照。
