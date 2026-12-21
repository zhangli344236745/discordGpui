# Design

- `DiscordApp::clear_soundboard_favorites(cx)`：`soundboard_favorites.clear()`；若 `soundboard_favorites_only` 为真置回 false；`cx.notify()`。
- 音板面板「收藏」行在标签旁新增「清空收藏」链接（id `voice-soundboard-favorites-clear`），仅在存在收藏时随收藏区显示。
