# Design

## 播放音量

- `sound::play_remote_controlled(url, start_ms, rate, volume)` 追加 ffplay `-volume {clamped}`（0–100）。
- `sound::play_remote(url, volume)`：macOS `afplay -v volume/100`；非 macOS ffplay `-volume`。
- 语音消息播放所有入口（开始/暂停恢复/变速重播/seek 重播）都传入当前 `output_volume`。
- 音板本端播放与远端 Soundboard 事件使用 `soundboard_playback_volume()`：
  - `soundboard_muted` 为 true 时为 0；
  - 否则按 `output_volume * soundboard_volume / 100` 向下取整。

## 偏好与界面

- `Preferences` 新增 `soundboard_muted: Option<bool>`、`soundboard_volume: Option<u8>`；旧配置缺省为 false/100，不改版本号。
- 设置页「音量」分组增加音板静音开关与音板音量滑杆（±5）。
- 语音房间音板面板标题行新增静音/取消静音与音量 −/+ 快捷控件。
