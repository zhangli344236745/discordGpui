# Design

## Context

`screen_paused` 与 `screen_target_last` 已由群通话实现；`toggle_screen_pause` 操作 `voice_screen_on` 并同步 `/voice/set-state`，该状态同样适用于频道语音。语音房间控制条目前只有摄像头与共享按钮。

## Goals / Non-Goals

**Goals：** 语音房间与群通话共享暂停/恢复体验一致；暂停/恢复不重新弹选择器。

**Non-Goals：** 私信通话暂停（其状态字段属于 `dm_call`）、共享区域裁剪、多个共享目标切换。

## Decisions

- 语音房间在 `voice_screen_on` 时追加一个 30×28 图标按钮：共享中显示 `MonitorPause`，暂停中显示 `MonitorPlay`。
- 点击调用同一 `toggle_screen_pause`，因此目标保存、帧清理、服务端同步逻辑完全复用。
- 「共享」按钮保持原有开/停语义；暂停状态点击它仍是停止。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 控制条变宽 | 仅共享时追加一个 30px 按钮，面板宽 300px 可容纳 |
| 私信通话误用 | 按钮只在语音房间渲染，DM 浮窗不受影响 |
