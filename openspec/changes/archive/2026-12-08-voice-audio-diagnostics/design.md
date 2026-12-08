# Design

## 音频处理

- `AudioProcessing { echo_cancellation, noise_suppression, auto_gain_control }` 通过 `VoiceCommand::SetAudioProcessing` 下发。
- 引擎调用 `PlatformAudio::configure_audio_processing`，`prefer_hardware_processing=true`。
- 配置后读取 `active_aec_type/active_ns_type/active_agc_type`，映射为 `硬件/软件/关闭` 上报 `VoiceEvent::AudioProcessing`。
- 默认全部开启；开关持久化，重连后补发。

## 连接诊断

- 引擎内 5 秒定时器调用 `Room::get_stats()`。
- RTT：订阅侧 `CandidatePair.current_round_trip_time` 最大值；无订阅流量时回退发布侧。
- 丢包/抖动：订阅侧 `InboundRtp` 中 `kind == "audio"` 的统计。
- 码率：发布/订阅 `Transport` 累计字节差分，首次采样返回 0；计数回退或间隔 < 0.5 秒返回 0。
- `VoiceEvent::Stats` 更新客户端状态，语音面板展示一行诊断；断开时清空。

## 取舍

- 不引入服务端存储，诊断只在本端展示。
- 不提供逐用户音量（LiveKit 当前 ADM 不暴露该能力）。
- 硬件不可用时自动回退软件处理，界面如实显示。
