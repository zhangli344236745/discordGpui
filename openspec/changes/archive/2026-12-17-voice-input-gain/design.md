# Design

- `record.rs` 新增 `recording_filter(gain_percent: u8)`：在原有 `highpass/lowpass/afftdn/dynaudnorm` 后追加 `volume={gain/100:.2}`；`Recorder::start_with_gain(gain)` 使用该滤镜，`start()` 保持 100%。
- `wav_to_ogg_with_gain(wav, gain)`：原生 WAV 转 Ogg 时通过 `-af volume=...` 应用增益；`wav_to_ogg` 保持 100% 包装。
- `MicCaptureSession::start_with_gain(gain)` 供语音消息录制使用；`start()` 保持 100%。原生路径的增益在 WAV→Ogg 转换时应用，ffmpeg 回退在采集滤镜应用。
- `sound::play_local(path, volume)` 通过现有平台播放命令带音量参数；麦克风测试与语音消息本地预览传入 `output_volume`。
