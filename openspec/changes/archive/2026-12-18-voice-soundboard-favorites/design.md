# Design

- 纯函数：
  - `toggle_soundboard_favorite(favorites: &mut Vec<String>, id: &str)`：存在则移除，否则追加；空 ID 忽略。
  - `remember_recent_sound(recent: &mut Vec<String>, id: &str)`：去重并插入首位，最多 5 项。
- 状态：`soundboard_favorites: Vec<String>`、`soundboard_recent: Vec<String>`；加载偏好时过滤空值、去重并截断（收藏按加载顺序，最近按顺序去重）。
- `toggle_soundboard_favorite(id, cx)` 更新收藏并通知；`start_soundboard_playback` 中记录最近播放（权限校验通过后或离线演示播放时）。
- UI：音效 chip 拆分主播放按钮与 ☆/★ 收藏按钮（`voice-soundboard-fav-{index}`）；面板新增「收藏」「最近播放」区域（`voice-soundboard-favorite-{index}` / `voice-soundboard-recent-{index}`），按当前搜索词过滤，无匹配维持「没有匹配的音效」。
