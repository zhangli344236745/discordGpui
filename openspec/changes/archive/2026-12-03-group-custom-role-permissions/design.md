# Design

## 数据

`group_roles` 新增 `can_manage_members`、`can_edit_info`，默认 false。

## 校验

有效权限 = 群主 OR（内置管理员且对应开关允许）OR（自定义角色对应权限为 true）。

- 改名/公告：`can_edit_info`
- 管理成员/添加成员：`can_manage_members`

## 客户端

- 角色行新增「管成员」「改资料」两个切换按钮。
- 点击调用 PATCH，成功后刷新群组摘要。
