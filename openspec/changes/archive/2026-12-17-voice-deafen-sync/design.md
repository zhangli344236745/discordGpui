# Design

## 引擎

- `VoiceCommand::SetDeafen(bool)`，引擎线程维护 `deafen` 状态。
- 有效静音规则统一为 `remote_audio_muted(deafen, local_muted) = deafen || local_muted`：
  - `TrackSubscribed` 按规则决定 `enable/disable`，并在 `RemoteAudio` 事件报告有效静音状态；
  - `SetDeafen` 遍历已订阅远端音频轨道重算；
  - `SetRemoteMuted` 更新本地集合后按同一规则重算，确保 Deafen 期间切换单人静音不会打开播放。
- 客户端 `headphones_on=true` 表示未 Deafen；下发给引擎与服务端的 `deaf = !headphones_on`。底栏、设置持久化与引擎重建都复用这个映射，不新增偏好字段。

## 状态同步

- `voice_participants.deaf` Boolean 默认 false；`PUT /voice/{room}/me` 接受 `deaf`，`_participants` 与 LiveKit 参与者投影均返回；webhook 更新保持该字段。
- `group_call_participants.deaf` Boolean 默认 false；`GroupCallStateIn` 接受 `deaf`，`_call_payload` 返回。
- 客户端 `sync_voice_state`、`sync_dm_call_state`、`sync_group_call_state` 均把 `deaf` 写入；`voice_set_state` 与 `set_group_call_state` 请求体新增 `deaf`。
- 切换 Deafen 时同步当前语音房间/私信通话/群组通话状态；离线时仅更新本地 UI 与偏好。

## 展示

- 语音房间参与者列表：本人行在 Deafen 时显示 `HeadphoneOff` 图标（危险色）；远端参与者 `deaf=true` 时显示 `EarOff` 图标。
- 群组通话参与者行：`deaf=true` 显示 `EarOff`，本人 Deafen 时同样显示。
- 服务端响应字段缺失时按 false 默认，兼容旧快照与离线缓存。
