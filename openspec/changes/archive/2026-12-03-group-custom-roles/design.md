# Design

## 数据

`group_roles`：id、group_id、name、color、position、created_at。
`group_dm_members.group_role_id` 可为空。

## 接口

- `POST /group-dms/{id}/roles`：群主，最多 10 个。
- `DELETE /group-dms/{id}/roles/{role_id}`：群主，删除时清空成员引用。
- `PATCH /group-dms/{id}/members/{user_id}/custom-role`：群主，role_id 为空表示清除。
- 摘要返回 `roles` 与成员 `custom_role_id`。

## 客户端

- 群组信息新增自定义角色输入、创建与删除列表。
- 成员行标签按钮循环：无标签 → 角色 1 → ... → 无标签。
- 标签只改变展示，不影响内置权限。

## 取舍

- 不做每角色权限位；权限仍由群主/管理员/成员与既有开关控制。
