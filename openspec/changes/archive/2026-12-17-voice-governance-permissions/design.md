# Design

## 权限

- `PERMISSIONS` 增加 `MUTE_MEMBERS`、`DEAFEN_MEMBERS`，位于 Voice 分组；`BASE_PERMISSIONS` 不默认授予。
- 权限接口返回有效能力：`manage_channels = MANAGE_CHANNELS`；`mute_members = MUTE_MEMBERS || MANAGE_CHANNELS`；`deafen_members = DEAFEN_MEMBERS || MANAGE_CHANNELS`。已有依赖 `MANAGE_CHANNELS` 的服务器无需补授权即可继续管理语音。
- 客户端权限清单同步 15 项；角色模板：管理员/版主允许 `MUTE_MEMBERS`/`DEAFEN_MEMBERS`，只读拒绝，成员继承。种子角色同步授予。

## 服务端 Deafen

- `voice_participants` 新增 `server_deaf` Boolean 默认 false；`/voice/join`、参与者列表与 `VOICE_STATE_UPDATE` 返回。
- `PATCH /voice/{room}/participants/{identity}` 新增 `action=deafen|undeafen`：
  - 权限：`DEAFEN_MEMBERS` 或 `MANAGE_CHANNELS`；
  - 设置 `server_deaf`，写入审计日志并广播最新参与者列表；RoomService 不参与该动作。
- 本地 `deaf` 与管理员 `server_deaf` 分离：`server_deaf` 仅管理员可改，`PUT /voice/{room}/me` 不改它。

## 客户端

- `DiscordApp` 记录 `voice_server_deafened`；有效 Deafen = `!headphones_on || voice_server_deafened`，统一驱动引擎 `SetDeafen`、底栏/语音面板图标。
- 收到自己 `server_deaf=true` 时提示并强制静音；本地耳机按钮被禁用（提示需管理员解除）；`server_deaf=false` 后恢复本地偏好。
- 退出语音时清理服务器 Deafen 状态。
- 语音参与者行增加服务器 Deafen 按钮（有权限时）与状态；静音/摄像头/共享按钮按 `voice_can_mute`，Deafen 按钮按 `voice_can_deafen`，移出按 `voice_can_moderate`。
- 离线模式保持现有本地演示行为。
