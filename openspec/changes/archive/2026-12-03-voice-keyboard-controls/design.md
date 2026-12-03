# Design

- `DiscordApp.voice_keyboard_target: Option<String>` 保存当前语音卡片 key。
- 点击播放区域时设置目标并让 `root_focus` 获得焦点。
- `handle_shortcut` 仅在根元素聚焦时处理语音按键：
  - `space`：复用 `toggle_voice_playback`
  - `left/right`：按当前速度折算位置后 ±5s
  - `home/end`：seek 到 0 / 时长
- 目标卡片使用 accent 边框提示。
- 切换会话/重置时清空目标。

## 取舍

- 不实现完整 Tab 焦点列表；点击选中 + 根焦点已覆盖键盘播放主路径。
- 方向键按 5 秒步进，不做长按连续 seek。
