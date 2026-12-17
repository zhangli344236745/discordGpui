# Design

## 服务端

- `PERMISSIONS` 增加 `USE_SOUNDBOARD`；`BASE_PERMISSIONS` 加入该权限（默认允许）。
- `POST /channels/{channel_id}/soundboard/{sound_id}/play`（`channel_context`）：
  - 频道必须是 voice/stage，否则 404；
  - 校验 `CONNECT_VOICE` 与 `USE_SOUNDBOARD`（频道级有效权限，`ctx.perms`）；
  - 音效不存在或不属于该服务器返回 404；
  - 返回与音板列表一致的音效对象（`id/name/url/mime/size/created_at`）。
- `GET /channels/{id}/voice/permissions` 增加 `"use_soundboard"`。

## 客户端

- 权限清单/角色模板/种子同步第 19 项：管理员/版主允许，只读拒绝，成员继承（基线允许）。
- `VoicePermissionsDto` 增加 `use_soundboard`；`voice_can_soundboard` 默认 true，拉取权限后更新；无权限时隐藏音板按钮。
- `play_soundboard` 在线流程：先调用服务端播放校验接口；成功后再发 LiveKit 数据包并本地播放；失败写入提示，不播放。离线模式保持本地演示播放。
