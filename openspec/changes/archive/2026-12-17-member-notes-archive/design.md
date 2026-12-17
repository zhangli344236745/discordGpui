# Design

## 数据模型

- `member_notes.archived: Boolean`（默认 false，非空）。不额外记录归档时间与操作人，审计日志保留操作人。
- 迁移 `add_member_notes_archived` 为现有表添加列，server_default false；降级删除列。

## 接口

- `POST /api/v1/servers/{server_id}/members/{user_id}/notes/{note_id}/archive`
- `POST /api/v1/servers/{server_id}/members/{user_id}/notes/{note_id}/restore`
  - 校验备注属于该服务器与该目标成员；不存在返回 404。
  - 权限：`KICK_MEMBERS`；若操作人不是作者，还需 `MANAGE_SERVER`（与删除一致）。
  - 设置 `archived=true/false` 并提交；返回 `{"id": note.id, "archived": note.archived}`。重复调用幂等。
  - 状态变化时写入成员审计日志（归档/恢复成员审核备注）。
- 列表与导出接口新增 `archived` 查询参数：
  - `active`（默认）：`archived == false`
  - `archived`：`archived == true`
  - `all`：不过滤
  - 非法值返回 422。
- `GET /servers/{id}/members/{user_id}/notes` 与 `GET /servers/{id}/member-notes` 的每条记录包含 `archived`；导出 CSV 列保持不变。
- 面向用户的清理接口 `POST /servers/{id}/member-notes/prune` 不改变：按时间删除全部备注，包括已归档。

## 客户端

- 审核备注浮层状态新增 `member_notes_scope: "active" | "archived" | "all"`，打开/关闭时重置为 `active`。
- 筛选芯片：「未归档」「已归档」「全部」；切换时清空提示并重新请求，接口携带 `archived={scope}`。
- 行内展示「已归档」标记；`can_delete` 为真时显示「归档」或「恢复」按钮，与「删除」并列。
- 在线操作调用归档/恢复接口，成功后刷新；失败显示错误提示。离线演示直接修改本地备注并在当前范围内即时隐藏/显示。
- 搜索与复制 CSV 仅在当前作用域返回的备注集合与搜索过滤结果上执行；前端额外按作用域过滤以保证离线即时生效。
- 新增文案（未归档/已归档/全部/归档/恢复/归档标记/成功与失败提示）补齐英文映射。
