# Design

- API：`update_event(event_id, title, description, category, channel_id, starts_at, duration_minutes)` 使用 `PATCH /api/v1/events/{event_id}`。
- 状态：`event_editing_id: Option<String>` 复用 `show_event_create` 与创建表单输入实体。
  - `start_event_edit(id, window, cx)` 回填字段；`event_channel` 经 `ensure_event_channel` 校正；`event_starts_in` 取活动相对分钟数并夹取编辑范围。
  - `toggle_event_create` 打开时清空 `event_editing_id`；重置会话时同样清理。
  - `create_event` 在完成标题/频道校验后，如有 `event_editing_id` 走更新分支：在线 PATCH（成功后关闭表单并 `refresh_structure`，失败保留表单并写提示），离线直接更新本地活动并记录审计。
- 发起人识别：`event_host_is_me(host, display_name, username)` 匹配「你」、当前显示名或用户名（非空时）；`DiscordApp::event_is_hosted_by_me` 包装。
- 筛选：`EventFilter::Hosted` 标签「我发起的」；`visible_events` 与面板计数使用 `event_is_hosted_by_me`。
- 时间同步：`hydrate` 解析 `starts_at` UTC ISO 时间并计算距当前分钟数（解析失败回退原 `live=-1 / upcoming=60` 逻辑）；提供纯函数测试。
