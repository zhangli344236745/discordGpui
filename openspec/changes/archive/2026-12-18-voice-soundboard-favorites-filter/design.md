# Design

- 状态 `soundboard_favorites_only: bool` 默认 false；`toggle_soundboard_favorites_only(cx)` 切换并通知；演示重置清零。
- UI：
  - 搜索行改为横向：搜索输入（flex_1）+ `filter_chip("仅看收藏", ..., "voice-soundboard-favorites-only", ...)`。
  - 主网格过滤条件：搜索匹配 && (!仅看收藏 || 收藏包含该音效)。
  - 「收藏」快捷区仅在非仅看收藏时显示；「最近播放」过滤同样遵守仅看收藏。
  - 空态：无音效沿用原提示；仅看收藏且没有任何已收藏音效显示「暂无收藏音效，点击 ☆ 收藏」；其余无匹配显示「没有匹配的音效」。
