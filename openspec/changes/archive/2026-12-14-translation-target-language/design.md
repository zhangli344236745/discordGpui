# Design

- `translation_target` 为空表示跟随当前界面语言。
- 设置页提供常用目标语言 Chip。
- `translate_message` 优先使用偏好，否则按界面语言决定 zh/en。
- 偏好字段写入 `Preferences`，自动保存并参与导出。
