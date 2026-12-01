# Design

## Context

录制命令只写 m4a；ffmpeg 可同时输出编码文件与原始 PCM；客户端已有 200ms 计时刷新。

## Goals / Non-Goals

**Goals：** 录音中显示实时音量波形；不阻塞录音。

**Non-Goals：** 精确 dB 表、采样级 FFT、录制前麦克风测试、降噪。

## Decisions

- **ffmpeg**：同一输入两个输出：AAC/m4a 文件 + `s16le/8k/mono` stdout。
- **读线程**：每 3200 字节（0.2 秒）计算 RMS，`try_send` 0–100，队列满则丢弃。
- **UI**：app 保留最近 48 个 level，每块 notify；停止/取消清空。
- **最终波形**：仍由完整文件 RMS 生成 32 段。
- **失败**：stdout 关闭/进程退出时线程退出；不影响录音文件。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| stdout 背压阻塞录音 | bounded 队列 + try_send 丢弃 |
| 电平尺度差异 | 乘 140 clamp 0–100，视觉用途 |
| 多输出平台差异 | 录制阶段需目标平台验收 |
