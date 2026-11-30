# Design

## Context

LiveKit `ActiveSpeakersChanged` 已映射为 `app.active_speakers`（显示名列表），视频宫格用其描边。参与者列表此前未使用该状态。远端屏幕共享帧通过 `apply_remote_video` 首次插入 `video_frames`。

## Goals / Non-Goals

**Goals：** 发言者在列表中可辨；远端开始共享时自动展示；不打扰用户已有聚焦。

**Non-Goals：** 本地发言高亮（本端回声）、波形动画、共享自动置顶排序、语音活动阈值调整。

## Decisions

- 列表行根据 `active_speakers` 包含参与者名称时加背景并提升文字颜色。
- `apply_remote_video` 仅在 `first && kind=="screen" && !local` 时，若处于群通话且 `video_focus.is_none()`，设置聚焦键。
- 首帧后标志不再满足，用户点击还原不会导致反复自动聚焦。
- 自动聚焦复用现有 `video_focus` 与宫格渲染，无新增状态。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 用户正在看摄像头时被切走 | 仅无聚焦时触发 |
| 多人同时开始共享 | 只聚焦最先到达的一路，其他可在宫格查看 |
| 发言名称不一致 | 与现有视频描边共用同一 `active_speakers` 数据源 |
