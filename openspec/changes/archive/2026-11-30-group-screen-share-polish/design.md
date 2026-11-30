# Design

## Context

语音引擎已支持 `SetScreen(bool)` 停止/整屏共享与 `SetScreenTarget(target)` 指定目标；客户端仅保存布尔共享状态。视频帧的 `identity` 为参与者显示名，`kind` 为 `camera` / `screen`。

## Goals / Non-Goals

**Goals：** 共享可暂停/恢复且不丢目标；画面有共享者与类型标识；共享画面可一键聚焦。

**Non-Goals：** 多路同时共享、共享区域裁剪/标注、暂停期间保留最后一帧、共享权限审批、服务端共享状态持久化。

## Decisions

- **暂停**：发送 `SetScreen(false)` 停止发布与采集，保留 `screen_target_last`，`screen_paused=true`。
- **恢复**：有目标时发送 `SetScreenTarget(target)`，否则 `SetScreen(true)`，并清除暂停标记。
- **状态上报**：`sync_voice_state` 的 `screen` 取 `voice_screen_on && !screen_paused`。
- **停止**：清除暂停、目标与本地屏幕帧；按钮语义保持「停止」。
- **标识**：复用 `VideoTile` 的 `identity/kind/local`，浮层左下角绘制半透明标签；聚焦视图额外提示「点击还原」。
- **聚焦入口**：扫描 `tiles` 中的 `screen`，在控制栏下方显示共享者与「聚焦/还原」。
- **摄像头联动**：关闭摄像头时若共享仍在，调用停止共享，修复此前只改本地布尔导致轨道残留的问题。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 恢复时目标窗口已关闭 | 引擎回报 `ScreenUnavailable`，状态回到未共享需用户重选 |
| 暂停被误认为停止 | 控制栏显示「恢复」，共享按钮显示「停止」 |
| 多人共享时只展示第一路入口 | 宫格仍可点击任意共享画面聚焦 |
| 系统权限 | 恢复沿用已授权目标，不再弹选择器 |
