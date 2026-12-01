# Design

## Context

录制使用 ffmpeg 写 m4a；已有上传与频道/群组/私信发送接口；消息 payload 可扩展。

## Goals / Non-Goals

**Goals：** 录制可计时/取消；发送前可试听与删除；消息有波形。

**Non-Goals：** 实时波形、播放进度/拖动、降噪、跨平台录制、转录。

## Decisions

- **录制**：`-t 300`；UI 每 500ms 更新秒数；取消时 kill 并删除临时文件。
- **预览**：`VoiceDraft{path,duration,waveform}`；停止后生成波形并进入预览；发送/删除后清理。
- **波形**：ffmpeg 解码 8kHz mono s16le，按 RMS 分 32 段归一化到 0–100。
- **协议**：频道/群组新增 `voice_waveform`；payload 存 `waveform`；私信直接放 payload。
- **展示**：消息卡片绘制波形条；预览区同样绘制。
- **持久化**：`VoiceMessage.waveform` 随快照保存。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| ffmpeg 解码耗时 | 后台停止后同步计算，文件短（≤5 分钟） |
| 临时文件残留 | 发送/删除/取消均清理 |
| 波形过大 | 最多 32 段，0–100 |
| 预览试听重叠 | 当前允许重叠，后续接可控播放 |
