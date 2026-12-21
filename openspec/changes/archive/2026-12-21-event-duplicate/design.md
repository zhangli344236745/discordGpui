# Design

- 纯函数 `event_duplicate_title(title: &str, english: bool) -> String`：中文 `"{title}（副本）"`，英文 `"{title} (copy)"`。
- `DiscordApp::duplicate_event(id, window, cx)`：
  - 清空 `event_editing_id` 与 `event_delete_confirm`，打开创建表单（`show_event_create=true`、`show_events=true`）。
  - 预填分类、落地频道（`ensure_event_channel` 校正）、描述、副本标题、时长（clamp 15..480）与开始偏移（已结束 60，其余 max(15).clamp(-240,10080)）。
  - 写 `event_notice = "已复制活动草稿，可调整后创建"`。
- 活动卡片操作区新增文字按钮 `event-duplicate-{id}`（标签「副本」）。
