# Design

- 纯函数：
  - `normalize_ptt_key(value: &str) -> &'static str`：支持 v/b/n/t（大小写不敏感），其他回退 `v`。
  - `next_ptt_key(current: &str) -> &'static str`：按 V → B → N → T → V 循环。
  - `ptt_key_label(key: &str) -> &'static str`：返回大写标签 V/B/N/T。
- `Preferences` 增加 `push_to_talk_key: Option<String>`；app 字段 `push_to_talk_key: String` 默认 `v`，加载时归一化，快照写回，重置设置恢复 `v`。
- `handle_shortcut` 与 `handle_key_up` 比较 `key == self.push_to_talk_key`；`cycle_push_to_talk_key` 更新按键、复位 `ptt_active` 并通知。
- 设置页在按键说话开关后追加 `device_row("按键说话按键", ...)` 与可选按键提示。
