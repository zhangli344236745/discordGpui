# Design

## 数据

`group_dms` 新增布尔字段，默认 true：

- `admin_can_manage_members`
- `admin_can_edit_info`
- `members_can_add`

## 校验

- 群主始终可执行。
- 管理员管理成员需 `admin_can_manage_members`；改名/公告需 `admin_can_edit_info`。
- 普通成员添加成员需 `members_can_add`；管理员/群主不受该开关限制。

## 客户端

- 群组信息新增“成员权限”三个开关，仅群主可见。
- 点击乐观更新并调用 PATCH；失败刷新真实状态。
