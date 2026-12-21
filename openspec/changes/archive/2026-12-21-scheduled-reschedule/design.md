# Design

- 服务端 `ScheduledPatch.send_at: int | None = None`；patch 中若提供：
  - `moment = datetime.fromtimestamp(body.send_at, UTC)`；
  - `< utcnow()+10s` → 400 VALIDATION_ERROR「发送时间至少需在 10 秒后」；
  - `> utcnow()+30d` → 400 VALIDATION_ERROR「发送时间不能超过 30 天」；
  - 通过则 `row.send_at = moment`。
- 客户端 API `reschedule_scheduled_message(message_id, send_at)` PATCH JSON `{send_at}`。
- 纯函数 `scheduled_reschedule_notice(delta_minutes, english)`：中文 `已延后 {delta} 分钟` / `已提前 {-delta} 分钟`，英文对应 `Delayed {n} min` / `Moved {n} min earlier`。
- `DiscordApp::reschedule_scheduled_message(id, delta_minutes, cx)`：查找 pending 项当前 send_at；目标 = 当前 + delta*60；若目标 < now+10 则提示「发送时间至少需在 10 秒后」不请求；异步 PATCH，成功 `schedule_notice = notice` 并 `load_scheduled_messages`，失败 `调整定时消息失败：{err}` 保留编辑态。
- 编辑面板在输入框下增加「提前 10 分钟」（`schedule-shift-earlier`）与「延后 10 分钟」（`schedule-shift-later`）按钮。
