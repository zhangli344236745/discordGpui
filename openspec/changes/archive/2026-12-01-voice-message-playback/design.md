# Design

## Context

现有 `play_remote` 下载后启动 afplay，无法停止或反馈进度；语音卡片只有静态波形。

## Goals / Non-Goals

**Goals：** 播放/停止、波形进度、自动复位、单实例。

**Non-Goals：** 暂停后从原位置继续、拖动定位、倍速、音量控制。

## Decisions

- **句柄**：`PlaybackHandle{stop flag, child slot}`；drop/stop 时 kill 子进程。
- **状态**：`voice_playback: Option<(key, started, duration, handle)>`。
- **点击**：同一条再次点击停止；不同条先停止旧的再播放。
- **进度**：按 `Instant` 计算，200ms 定时刷新；到时长自动清空。
- **展示**：播放中的波形前 N 段用强调色，图标变为停止。
- **清理**：停止/结束/切换时 drop 句柄，删除临时文件。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 下载耗时进度提前 | 进度按开始时间计算，可能略快，后续接真实音频时钟 |
| 暂停语义 | 当前为停止，重新点击从头播放 |
| 多卡片状态 | 单实例状态，避免叠音 |
