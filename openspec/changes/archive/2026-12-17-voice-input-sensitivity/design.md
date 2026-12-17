# Design

- 新增 `src/voice/vad.rs`：
  - `threshold(sensitivity: u8) -> u8`：把 0–100 灵敏度线性映射为 3–35 的 0–100 电平门限；灵敏度越高门限越低（默认 50 → 19）。
  - `is_voice_active(level: u8, sensitivity: u8) -> bool`：`level >= threshold(sensitivity)`。
- `Preferences` 增加 `input_sensitivity: Option<u8>`；旧配置缺省按 50 处理并在 `reset_settings` 中恢复 50。
- 麦克风测试：使用最近一个电平与门限比较，电平条中达到门限的活跃段使用强调色，未达门限的活跃段使用次要色，并显示门限值与实时状态。
- 语音消息录制：录音期间任一电平达到门限即置 `voice_record_detected=true`；`VoiceDraft` 保存 `voice_detected`，预览区在未检测到语音时显示提示；录音完成提示区分是否检测到语音。
- 在线语音引擎本身不改变本地/远端轨道发送，不影响服务端 ActiveSpeakers 判定。
