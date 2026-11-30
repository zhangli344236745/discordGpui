# Design

## Context

服务端治理接口已校验 `MANAGE_CHANNELS`，但客户端没有权限数据。`active_speakers` 已由 LiveKit 事件维护，视频平铺已使用，语音列表尚未使用。

## Goals / Non-Goals

**Goals：** 无权限用户不看到管理按钮；加入即知道权限；发言者在列表中可辨。

**Non-Goals：** 完整权限矩阵下发、按频道覆盖权限计算、角色变更实时推送（重新加入/重连刷新）。

## Decisions

- **接口**：`GET /channels/{channel_id}/voice/permissions` 要求语音频道与 `CONNECT_VOICE`，返回 `{"manage_channels": bool}`。
- **状态**：`app.voice_can_moderate` 默认 false；加入成功与重连加入成功后调用；离开语音重置。
- **展示**：`manageable = user_id 非空 && voice_can_moderate`，按钮门禁仅影响 UI，服务端仍二次校验。
- **发言高亮**：自身匹配 `active_speakers` 中的「你」或显示名；他人按参与者名称匹配，命中时加背景并使用强调色。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 权限变更后未刷新 | 重连/重新加入会刷新；后续可接权限事件 |
| 名称重复导致高亮误判 | 与现有视频描边共用同一数据源，保持一致 |
| 离线/演示模式 | 默认无权限，不显示治理按钮 |
