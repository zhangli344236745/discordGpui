# Design

## Context

录制使用 ffmpeg AAC；实时 PCM 与最终波形均依赖同一输入。ffmpeg 构建包含 libopus、afftdn、dynaudnorm。

## Goals / Non-Goals

**Goals：** Opus、基础降噪/增益、10 分钟；保持实时电平与最终波形。

**Non-Goals：** Krisp 级 AI 降噪、双通道立体声、可调降噪强度、响度标准化两遍。

## Decisions

- **编码**：`libopus -b:a 64k -vbr on`，容器 Ogg。
- **滤镜**：`highpass=f=80,lowpass=f=8000,afftdn=nf=-25,dynaudnorm=f=150:g=15`。
- **双输出**：音频文件与 s16le 实时 PCM 都应用同一滤镜。
- **时长**：`-t 600`，客户端计时与上限同步 10:00。
- **MIME**：`audio/ogg`。
- **兼容**：server 已限制 voice_duration_ms ≤ 600000。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| afftdn 增加 CPU | 语音短，单路录制可接受 |
| Opus 平台差异 | ffmpeg 自带 libopus，合成音频已冒烟 |
| 文件更大 | VBR + 64k，10 分钟约 4–5MB |
| 滤镜音质 | 仅基础处理，后续可提供开关 |
