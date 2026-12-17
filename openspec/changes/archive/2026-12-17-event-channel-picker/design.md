# Design

- 纯函数：
  - `event_channel_choices_for(server: &Server) -> Vec<(String, ChannelKind)>`：按分类与频道顺序提取 `Text/Voice/Stage` 频道（排除 `Forum`）。
  - `default_event_channel_in(choices) -> Option<String>`：优先第一个 `Voice/Stage`，否则第一个可用频道。
  - `next_event_channel_in(choices, current) -> Option<String>`：找到当前频道下一项并环绕；当前不在列表时返回第一项。
- `DiscordApp` 方法：
  - `event_channel_choices()` / `default_event_channel()` / `cycle_event_channel(cx)`。
  - `ensure_event_channel()`：打开创建表单或切换服务器时把 `event_channel` 校正为当前服务器的有效频道。
  - `create_event` 校验 `event_channel` 在可选列表中；无可用频道时提示「当前服务器没有可用频道」并返回。
- 创建表单按钮显示频道类型图标（Hash/Volume2/Radio）与频道名，点击经 `cycle_event_channel` 循环真实频道。
