# Design

## 键位对齐

`src/data/models.rs` 的 `PERMISSIONS` 改为服务端契约键位：

`VIEW_CHANNEL`、`CREATE_INVITE`、`SEND_MESSAGES`、`MENTION_EVERYONE`、`CONNECT_VOICE`、`SPEAK`、`MANAGE_MESSAGES`、`MANAGE_CHANNELS`、`MANAGE_ROLES`、`MANAGE_SERVER`、`KICK_MEMBERS`、`BAN_MEMBERS`、`ADMINISTRATOR`。

客户端角色权限矩阵的读写、`PermissionGrant.permission` 与后端完全一致；旧快照中的未知键自然视为未设置。

## 成员权限检查

`GET /api/v1/channels/{channel_id}/members/{user_id}/permissions`

- 需要调用者在当前频道具备 `MANAGE_CHANNELS` 或 `MANAGE_ROLES`。
- 返回目标成员的角色列表、是否服务器所有者、最终权限集合（已叠加频道覆盖）。
- 非管理员返回 403；非成员返回 404。

客户端：

- 服务器频道成员右键菜单新增「查看频道权限」。
- 弹层显示目标成员、角色来源标签与 13 项最终权限。
- 只读检查，不修改状态。

## 取舍

- 不展开每条权限的来源角色明细，只展示角色列表与最终结果。
- 键位修正不做旧小写键迁移；旧客户端快照中的小写授权不会匹配服务器数据，重新拉取后即可恢复。
