# Design

## 服务端

- `voice_participants.server_muted` Boolean 默认 false。
- `moderate_participant`：
  - `mute`：`server_muted=True`、`mic=False`，仍调用 RoomService（启用时）；
  - `unmute`：`server_muted=False`、`mic=True`；
  - 其他动作保持原有逻辑；`server_deaf` 不受影响。
- `PUT /voice/{room}/me`：`mic` 更新在 `server_muted=true` 时强制落为 false；`server_muted` 只由管理员动作修改。
- 响应 `participants` 增加 `server_muted`。

## 客户端

- `DiscordApp` 增加 `voice_server_muted: bool`，与 `mic_on` 本地偏好正交；有效开启麦克风 = `mic_on && !voice_server_muted`。
- 收到自己 `server_muted=true` 时提示并强制关闭采集；本地 `toggle_mic` 被拒绝并提示管理员解除；解除后恢复本地 `mic_on` 并同步状态。
- `sync_voice_state`、`start_voice_engine` 使用有效麦克风状态；`voice_server_muted` 在离开语音时清理。
- 语音房间、底栏、频道头部与 Stage 的麦克风状态使用有效开关；参与者行显示「服务器静音」标记。
