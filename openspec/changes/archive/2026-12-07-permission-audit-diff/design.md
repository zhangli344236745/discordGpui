# Design

## 数据

`permission_changes`：server_id、actor_id、scope（server/channel）、channel_id、changes JSON、created_at。

`changes[]`：`{role_id, permission, before, after}`，状态为 allow/deny/inherit。

## 记录

保存变更前快照，应用后重新查询，仅保存有差异的项。
覆盖：服务器权限矩阵、单频道覆盖、批量频道覆盖。

## 查询

`GET /servers/{id}/permissions/changes?limit=50` 返回操作者、频道名与差异。
`GET .../changes.csv` 导出最近 500 条。

## 客户端

审核日志页顶部展示最近 20 条差异，角色名与中文状态；导出 CSV 到剪贴板。

## 取舍

- 不记录角色创建/删除本身；
- 不记录成员角色授予；
- 差异保留不自动清理。
