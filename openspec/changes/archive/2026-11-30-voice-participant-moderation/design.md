# Design

## Context

服务端 `PATCH /voice/{room}/participants/{identity}` 已存在：校验 `MANAGE_CHANNELS`，启用 LiveKit RoomService 时调用 `MutePublishedTrack` / `RemoveParticipant`，否则回退修改 `voice_participants` 投影并广播 `VOICE_STATE_UPDATE`。客户端此前未调用。

## Goals / Non-Goals

**Goals：** 管理员操作真实生效；失败可恢复；列表显示摄像头/共享状态。

**Non-Goals：** 客户端权限预判（无本地权限表）、服务器静音持久化到跨房间、发言者强制闭麦的本地引擎同步、批量操作。

## Decisions

- **模型**：`VoiceParticipant` 增加 `user_id`、`camera`、`screen`；`muted` 继续表示服务端投影的 `mic=false`。
- **调用**：`moderate_voice_participant(room, user_id, action)`；动作 `mute`/`unmute`/`remove`。
- **乐观更新**：静音先切换本地图标，移出先移除行；失败时提示并 `refresh_voice_participants`。
- **身份**：真实参与者使用服务端 `user_id`；本地种子数据 `user_id` 为空，隐藏管理按钮。
- **事件**：`VOICE_STATE_UPDATE` 解析 `user_id/camera/screen` 重建列表；加入与重连响应同样填充。
- **权限**：客户端不预判，服务端返回 403 时提示「静音操作失败 / 移出语音失败」。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| RoomService 不可达 | 服务端回退投影表；客户端靠事件刷新 |
| 事件丢失 | 失败路径主动拉取 `/voice/participants` |
| 非管理员看到按钮 | 服务端 403 + 提示；后续可下发权限表再隐藏 |
| 本地演示数据 | `user_id` 为空时不显示操作 |
