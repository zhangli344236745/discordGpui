# Design

- 服务端 `reminders.deliver_due`：`target_kind="reminder"`，`target_id=f"{row.kind}:{row.scope_id}:{row.message_id}"`（kind 为 channel/dm/group；各 ID ≤24 字符，总长 ≤57 < 64）。
- 客户端模型 `Notification` 增加 `message_id: Option<String>`；所有本地/聚合构造点为 `None`。
- 通知解析：
  - `hydrate`：若 `target_kind=="reminder"`，按 `:` 拆为基础 kind、scope_id、message_id；用基础 kind/scope_id 解析现有目标（channel/dm/group），并填入 `message_id`。旧目标不变。
  - 实时通知 `notification_from_dto` 同样解析后再调用 `backend_notification_target`。
- 点击：
  - 若带 `message_id`，频道目标使用 `select_server`/`select_channel` 正确加载，私信/群组走现有 `open_dm`/`open_group`；
  - `jump_to_message_id` 在当前消息切片查找并 `reveal_message` 高亮；未找到则设置 `pending_jump = (session_key, message_id)`，若还有更早消息则 `load_older_messages` 继续加载，加载完成后沿用既有 `position_after_open → try_reveal_pending` 定位。
