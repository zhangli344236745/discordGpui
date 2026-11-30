# Design

## Context

语音引擎把远端视频帧写入 `video_frames`（identity/kind），`video_tiles` 已按说话/屏幕/摄像头排序。
DM 通话已有完整浮窗；群通话缺少展示与摄像头/屏幕控制。

## Goals / Non-Goals

**Goals：** 群通话画面可见、摄像头/屏幕可控、加入提示清楚。

**Non-Goals：** 画中画拖拽、逐参与者静音、宫格分页、共享选择器改造。

## Decisions

- **浮窗**：群聊且有 active 通话时显示；未连接只显示参与者与加入按钮，避免误触控制。
- **宫格**：最多 6 路（2 列），剩余数量提示；无帧时退回头像列表。
- **摄像头**：新增 `toggle_group_call_camera`，更新全局 `voice_camera_on` 并发送 SetCamera，
  关闭时移除本地 camera 帧；仅视频通话显示按钮。
- **屏幕共享**：复用 `request_screen_share`。
- **结束权限**：与服务端一致（发起人或群主）；离开/结束都断开本地引擎。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 无视频帧时大片空白 | 回退参与者头像列表 |
| 与 DM 浮窗重叠 | 群通话仅群视图、DM 浮窗仅私信，互斥 |
| 摄像头关闭后残留帧 | 关闭时移除本地 camera 帧 |
| 参与者很多 | 仅展示 6 路并提示剩余数量 |
