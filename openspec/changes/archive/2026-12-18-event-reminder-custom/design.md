# Design

- 纯函数：
  - `EVENT_REMINDER_PRESETS: [u32; 5] = [0, 5, 15, 60, 120]`。
  - `clamp_event_reminder(current: u32, delta: i32) -> u32`：`current` 先钳制到 0..=1440，再加减 delta 并钳制到 0..=1440。
  - `event_reminder_custom_label(minutes: u32, english: bool) -> String`：中文 `提前 {n} 分钟`，英文 `{n} min before`。
- `DiscordApp::adjust_event_reminder(id, delta, cx)`：读取当前活动 reminder_minutes，用纯函数计算新值，变化时调用 `set_event_reminder`（在线 `PUT /rsvp going=true reminder_minutes`，离线本地写入）。
- 卡片在预设 chips 后：若当前 `reminder_minutes` 非 0 且不在（5,15,60,120）预设中，显示一个 active 样式自定义 chip（`event-reminder-custom-{id}`）；随后显示 `−5` / `+5` 两个按钮（`event-reminder-dec-{id}` / `event-reminder-inc-{id}`）。
