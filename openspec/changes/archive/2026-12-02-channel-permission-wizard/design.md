# Design

## 入口

服务器文字/语音频道的操作菜单新增「频道权限」，打开弹层。

## 弹层

- 左侧：服务器角色列表（不含 @everyone 以外的特殊逻辑）。
- 右侧常用权限：
  - 查看频道 `VIEW_CHANNEL`
  - 发送消息 `SEND_MESSAGES`
  - 添加反应 `ADD_REACTIONS`
  - 附加文件 `ATTACH_FILES`
  - 管理消息 `MANAGE_MESSAGES`
  - 连接语音 `CONNECT`
- 每项三态按钮：继承 / 允许 / 拒绝；颜色区分。
- 底部「保存」提交当前角色的全部六项；「重置」全部改为继承。

## 数据流

- 打开时 `GET /channels/{id}/overrides` 拉取全部覆盖，按 `(role_id, permission)` 存入 `HashMap`。
- 本地切换只改 `HashMap`；保存时组装当前角色的六项 `{role_id, permission, state}` 调用 `PUT`。
- 保存成功提示并重新拉取；失败保留本地状态并提示。
- 角色 ID 通过 `remote.roles` 的 `server/name` 映射获得。
- 非管理员由服务端返回 403，客户端显示错误。

## 取舍

- v1 只覆盖六个高频权限，不做完整 13 项矩阵。
- 保存时只提交当前角色，避免误改其他角色。
- 不新增后端接口，保证契约稳定。
