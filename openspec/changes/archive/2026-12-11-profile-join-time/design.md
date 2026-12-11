# Design

- `ProfileInfo` 增加 `joined: Option<String>`。
- 从当前服务器成员聚合，使用 `Member::joined_label`。
- 中文「刚刚加入 / N 分钟前加入」；英文「joined just now / joined N min ago」。
- 资料卡有值时显示日历图标与文案。
