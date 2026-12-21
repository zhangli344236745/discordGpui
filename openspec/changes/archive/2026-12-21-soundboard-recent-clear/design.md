# Design

- `DiscordApp::clear_soundboard_recent(cx)` 清空 `soundboard_recent` 并 `cx.notify()`；偏好快照自动写回空数组。
- 音板面板「最近播放」行在标签旁新增「清空」链接（id `voice-soundboard-recent-clear`）；清空后该快捷区随空列表消失。
