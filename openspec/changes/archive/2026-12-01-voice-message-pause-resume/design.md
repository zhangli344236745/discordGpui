# Design

## Context

`voice_playback` 原先只记录开始时间与句柄，点击同一语音会直接停止；`ffplay` 支持 `-ss` 从指定秒数开始。

## Goals / Non-Goals

**Goals：** 暂停保存位置、继续从位置播放、单实例、自动结束。

**Non-Goals：** 拖动进度条、暂停时保持解码器、精确音频时钟、跨设备同步。

## Decisions

- **状态**：`VoicePlaybackState{key,url,duration,position,started,handle,generation}`。
- **暂停**：计算已播放偏移并累加到 position，drop 句柄，generation++。
- **继续**：用 `ffplay -ss position` 新建句柄，started=now，generation++。
- **进度**：position + started.elapsed，UI 200ms 刷新。
- **切换**：不同消息直接替换状态并停止旧句柄。
- **自动结束**：达到 duration 清空状态。
- **回归**：generation 防止旧 ticker 干扰新播放。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| ffplay 缺失 | 语音录制依赖 ffmpeg，文档注明需 ffplay |
| 恢复有启动延迟 | 位置准确，延迟约进程启动时间 |
| 暂停与下载中 | 句柄在下载线程中创建，暂停后停止标志生效 |
| 拖动仍缺失 | 后续单独实现 seek bar |
