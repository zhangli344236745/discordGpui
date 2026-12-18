# Design

- 纯函数 `event_time_label(event, english)`：按时长/状态输出中英文相对时间（如 `Starts in 45 min` / `Live · started 5 min ago` / `Ended 30 min ago`）。
- 纯函数 `event_share_text(event, english)`：输出多行摘要：
  - 中文 `【活动】标题` + 状态/时间/地点/发起人/时长 + 非空描述。
  - 英文 `[Event] title` + `Status/Time/Location/Host/Duration`。
- `DiscordApp::copy_event_summary(id, cx)` 查找活动，写入剪贴板并设置 `event_notice = "已复制活动信息"`。
- 卡片时间改用本地化 time label；操作区新增复制图标按钮 `event-copy-{id}`。
