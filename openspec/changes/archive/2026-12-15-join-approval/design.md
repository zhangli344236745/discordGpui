# Design

- `join_requests` 以 `(server_id, user_id)` 唯一；被拒绝后重新申请复用记录并重置为 pending。
- 审批通过复用 `_add_member_from_join`：成员、计数、@everyone、入群自动角色、欢迎消息与事件。
- 列表/审批/拒绝均要求 `MANAGE_SERVER`。
- 开启审批不影响邀请链接加入；只作用于发现页加入。
- 客户端概览开关乐观更新，失败回滚并提示。
