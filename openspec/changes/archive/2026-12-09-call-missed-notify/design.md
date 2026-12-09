# Design

## 通知

- 在 `expire_ringing` 写入摘要后调用 `notifications.create`：
  - `kind="call"`；
  - `target_kind="dm"`，`target_id=call.dm_id`；
  - `actor_id=call.caller_id`，被叫方为接收者。
- 标题固定「未接来电」，正文为主叫显示名 + 语音/视频。
- 通知中心已有的未读计数与事件推送直接复用。
- 同一呼叫只会超时结束一次，天然不会重复通知。

## 参与者交互

- 通话摘要卡片按参与者逐项渲染为可点击文本。
- 点击后 `toggle_profile` 打开资料卡；名称一次性 leak 成 `'static str`，与现有作者/提及交互一致。
- 参与者超过一行时自动换行，不再截断为「A、B、C」。
