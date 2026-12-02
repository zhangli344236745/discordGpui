# Design

## 数据

`roles` 新增：

- `icon VARCHAR(32) NOT NULL DEFAULT ''`

图标使用 emoji 或短文本，不引入图片上传、对象存储与审核链路，保持轻量。

## 接口

- `RoleCreate` / `RolePatch` 新增 `icon: str | None`，最大 32 字符，保存前 `strip()`。
- `_role_out` 返回 `icon`；`ROLE_CREATE` / `ROLE_UPDATE` 自动携带。
- 空字符串表示移除图标，不限制 `@everyone`。

## 客户端

- `RoleDto` 与本地 `Role` 增加 `icon`，旧快照缺字段时为空。
- 角色设置列表：有图标显示图标文本，否则显示原来的颜色圆点。
- 角色详情：图标输入框 + 「保存图标」，复用 `PATCH /roles/{id}`。
- 成员列表分组标题：角色分组显示角色图标；在线/离线分组保持原样。
- 实时 `ROLE_UPDATE` 刷新后同步列表与成员分组。

## 取舍

- 不做图片图标上传；emoji 已能满足社区辨识需求。
- 不限制图标内容为单一 emoji，允许短文本（如 `MOD`），由服务端统一长度限制。
