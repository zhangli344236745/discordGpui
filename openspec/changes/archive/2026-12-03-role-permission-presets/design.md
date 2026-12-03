# Design

## 模板

| 模板 | 允许 | 其余 |
| --- | --- | --- |
| 只读 | VIEW_CHANNEL | SEND/MENTION/MANAGE 拒绝 |
| 成员 | VIEW_CHANNEL、CREATE_INVITE、SEND_MESSAGES、MENTION_EVERYONE、CONNECT_VOICE、SPEAK | 管理类继承 |
| 版主 | 成员 + MANAGE_MESSAGES、KICK_MEMBERS、BAN_MEMBERS | MANAGE_* 高层继承 |
| 管理员 | 全部 13 项允许 | — |

## 数据流

- 点击模板后删除当前角色的旧 grant，写入模板中非继承项。
- 组装 13 项 `{role_id, permission, state}`，调用现有权限矩阵接口。
- 成功刷新结构；离线仅本地更新并提示。

## 取舍

- 不自动创建角色，只调整当前选中角色。
- 模板是前端常量，后续可扩展为服务器自定义模板。
