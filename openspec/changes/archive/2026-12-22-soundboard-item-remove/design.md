# Design

- 纯函数 `remove_soundboard_favorite(favorites, id) -> bool` 与 `remove_recent_sound(recent, id) -> bool`：存在则移除并返回 true，空 ID 或不存在返回 false。
- `DiscordApp::remove_soundboard_favorite` / `remove_recent_sound` 调用纯函数并通知；偏好快照自动保存。
- 收藏/最近播放 chip 拆为名称点击区（点击播放）与 × 按钮（点击移除），chip 数据同时携带音效 ID 用于移除。
