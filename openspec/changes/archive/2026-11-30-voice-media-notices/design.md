# Design

## Context

`voice_participants` 由 `VOICE_STATE_UPDATE` 重建，包含 `user_id/camera/screen`。`voice_status` 已展示 `voice_notice`，语音房间可折叠。

## Goals / Non-Goals

**Goals：** 共享开始不被错过；状态变化有明确提示；快速看到媒体数量。

**Non-Goals：** 系统通知、声音提示、其他频道的媒体状态、参与者级别的历史记录。

## Decisions

- 事件处理前缓存 `user_id -> (screen, camera)`，重建后逐人比较。
- 仅对已存在且非本端的参与者提示，避免首次快照刷屏。
- 共享开始：`voice_notice` + `show_voice_room=true`；停止共享与开启摄像头只更新提示。
- 房间标题下展示聚合计数，自端状态计入，暂停共享仍计入共享数。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 事件抖动 | 只在布尔值变化时提示 |
| 自动展开打扰 | 仅共享开始触发，且用户可随时收起 |
| 计数与列表不一致 | 同源 `voice_participants` + 本端状态 |
