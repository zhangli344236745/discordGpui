# Design

- 纯函数 `remove_voice_history_record(records, target) -> bool` 与 `remove_call_history_record(records, target) -> bool`：按值查找首条相等记录并移除，返回是否移除。
- `DiscordApp::remove_voice_history` / `remove_call_history` 调用纯函数并通知；快照持久化自动保存。
- 语音记录行直接追加删除按钮；通话记录行拆为可点击的发起通话区域与独立删除按钮，避免嵌套点击冲突。
