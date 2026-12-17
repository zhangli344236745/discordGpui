# Design

## 服务端

- 在 `moderate_participant` 完成权限校验并加载目标参与者后：
  - 若操作者不是服务器所有者、且 `identity != user.id`：
    - 计算 `actor_top = top_role_position(db, server_id, user.id)` 与 `target_top = top_role_position(db, server_id, identity)`；
    - 若 `actor_top <= target_top`，抛出 403 `FORBIDDEN`：「无法操作角色不低于自己的成员」。
  - 所有者短路与 `top_role_position` 的 owner 极大值一起保证所有者可管理任何人。
- 目标用户不存在或无角色时 `top_role_position` 为 -1，有角色操作者可管理无角色成员。

## 客户端

- 现有治理操作失败统一写入 `automod_notice`（或对应动作提示）并刷新参与者列表；无需新增字段。
- 服务端返回的错误 `user_message()` 直接显示在提示中。
