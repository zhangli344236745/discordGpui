# Design

- 删除条件：`server_id` 匹配且 `created_at < now - days`；返回 `deleted` 与审计记录。
- 权限使用 `MANAGE_SERVER`（比 KICK_MEMBERS 更严格）。
- 客户端弹层复用通用 `dialog` 组件与 InputState，默认值 30。
- 成员页复用批量导出提示位展示清理结果。
