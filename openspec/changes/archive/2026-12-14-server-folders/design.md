# Design

## 数据

- `server_folders(id, user_id, name, collapsed, position, server_ids JSON, created_at)`。
- `server_ids` 保留文件夹内顺序；文件夹顺序用 `position`。
- 每个用户最多 10 个文件夹，名称长度 1–32 且不可重名。

## 接口

- `GET /users/@me/server-folders` → `{folders: [...]}`。
- `POST /users/@me/server-folders` `{name}` → 文件夹。
- `PATCH /users/@me/server-folders/{id}` `{name?, collapsed?, server_ids?}`。
- `DELETE /users/@me/server-folders/{id}`。
- `server_ids` 校验服务器存在且当前用户已加入；写入时从其它文件夹移除相同 ID。

## 客户端

- `ServerFolder` 同时保存 `server_ids`（同步）与 `server_names`（本地渲染）。
- 服务器栏按服务器首次出现的位置插入文件夹，未分组服务器保持原顺序。
- 文件夹折叠状态是用户设置，PATCH 失败回滚并提示。
- 设置页可新建、重命名、折叠、删除，并用服务器芯片切换成员。
- 离线时使用本地快照，联网启动后以服务端返回覆盖。
