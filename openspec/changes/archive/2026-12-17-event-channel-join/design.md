# Design

- `ServerEvent` 增加 `channel_id: Option<String>`（`#[serde(default)]` 兼容旧持久化快照）；`ServerEvent::new` 初始化为 `None`。
- `hydrate` 在转换 `ServerEventDto` 时写入 `channel_id`。
- `DiscordApp::event_channel_target(event)`：按活动所属服务器名查找服务器；优先用 `channel_id` 在 `remote.channels` 中匹配频道，缺少/未命中时按频道名兜底。
- `DiscordApp::join_event_channel(id, window, cx)`：
  - 仅 `Live` 活动可加入，否则写 `event_notice`。
  - 解析目标频道类型，仅 `Voice` / `Stage` 可加入；文字/论坛或无法解析时写提示。
  - 必要时 `select_server`、`select_channel` 切换；语音未连接到同一频道时调用 `toggle_voice`。
  - Stage 在线时异步拉取 `stage`，取得 stage id 后调用 `join_stage` 并 `refresh_stage`。
- 活动卡片在渲染时计算 `joinable = event.status() == Live && 频道类型为 Voice/Stage`，显示 `event-join-channel-{id}` 按钮。
