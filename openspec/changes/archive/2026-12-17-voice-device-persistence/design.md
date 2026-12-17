# Design

- `Preferences` 增加 `audio_input_device_id/name` 与 `audio_output_device_id/name` 可选字段；旧配置缺省为 None。
- `apply_preferences`：ID 非空时恢复 `voice_input_device`/`voice_output_device` 为 `Some((id, name))`；名称为空时显示占位名。
- `preferences_snapshot` 保存当前选择；未选择时不写 ID。
- `start_voice_engine` 向引擎队列下发 `SetRecordingDevice`/`SetPlayoutDevice`（已有设备 ID 时）。
- 设备列表事件到达时：
  - 已保存设备仍在列表：保留；
  - 已保存设备不存在或未选择：回退到列表首个设备，并通过当前引擎句柄下发切换。
- 现有循环切换逻辑更新 app 状态，随偏好快照持久化。
