# Design

## 模板

`{version, roles:[{name,is_everyone,color,icon,position,permissions}], channel_overrides:[{channel_name,role_name,permission,state}]}`。

- 权限只含 allow/deny；
- 频道覆盖按名称可跨服映射；
- 最多 50 角色 / 500 覆盖。

## 导入

- @everyone 复用现有角色；
- 同名角色合并，不覆盖颜色/名称；
- 缺失角色创建，位置不超过操作者层级；
- 模板权限先清空目标角色授权再写入；
- 频道覆盖逐项替换；
- 记录权限差异并刷新客户端结构。

## 取舍

- 不导入成员角色分配；
- 不导入角色层级排序；
- 不支持多模板存储。
