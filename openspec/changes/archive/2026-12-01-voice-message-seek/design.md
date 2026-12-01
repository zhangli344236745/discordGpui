# Design

## Context

`VoicePlaybackState` 已有 position/started/handle/generation；`ffplay -ss` 支持从指定位置开始。GPUI 的 `on_drag_move` 提供拖动元素 bounds 与指针位置。

## Goals / Non-Goals

**Goals：** 拖动波形跳转；播放/暂停状态均可定位。

**Non-Goals：** 点击波形自动播放、键盘 seek、精确音频时钟、跨设备同步。

## Decisions

- **拖动**：波形容器 `on_drag` + `on_drag_move`，用 `(x-origin)/width` 计算比例。
- **跳转**：`seek_voice_playback` 更新 position；播放中用 `play_remote_controlled(url,position)` 重建句柄并 generation++。
- **暂停**：仅更新 position，恢复时从该位置开始。
- **边界**：比例 clamp 0–1，位置 clamp 到时长。
- **刷新**：沿用 200ms ticker，拖动时即时 notify。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 拖动时频繁重启播放 | 仅播放中重启，短语音影响小；后续可节流 |
| 拖动结束触发点击 | GPUI 拖拽与点击区分；必要时后续加吞点击 |
| 无 ffplay | 录制依赖 ffmpeg，文档注明 ffplay |
