# Design

- `Preferences.voice_playback_rate: Option<u16>`，存 50/100/150/200。
- `current_preferences()` 写入 `rate * 100` 四舍五入。
- `apply_preferences_fields()` 读取后除以 100，并校验属于 `VOICE_RATES`；非法值忽略。
- 现有自动保存机制按 JSON 差异写盘，无需新增保存入口。
