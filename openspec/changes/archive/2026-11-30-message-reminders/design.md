# Design

## Context

通知中心已有 `notifications.create` 与 `NOTIFICATION_CREATE`，支持频道/私信目标；群组通知客户端已有 `NotificationTarget::Group`。后台已有 retention/calls 的定时任务模式。

## Goals / Non-Goals

**Goals：** 任意消息可定时提醒；到期可靠投递；可查看与取消。

**Non-Goals：** 重复提醒、提醒时区自定义、提醒编辑、跨设备实时同步列表（重新打开浮层即刷新）。

## Decisions

- **模型**：`message_reminders(user_id, kind, message_id, scope_id, title, body, remind_at, sent_at, canceled_at)`。
- **创建**：解析消息并校验可见性；保存标题与摘要快照，消息之后被删也能提醒。
- **列表**：默认只返回 pending（未发送、未取消），可按 `message_id` 过滤。
- **取消**：只能取消自己的 pending 提醒；已发送/已取消幂等忽略。
- **后台**：每 10 秒扫描 `remind_at <= now`，`notifications.create(kind="reminder")` 后标记 `sent_at` 并提交，单次最多 100 条。
- **客户端**：消息菜单打开提醒浮层；预设 10/60/1440 分钟；浮层内列出待处理提醒并可取消。
- **通知**：`target_kind` 复用 channel/dm/group 与对应 scope_id；客户端映射为频道、私信或群组跳转。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 多 worker 重复投递 | 单 worker 现状；后续可用行锁或 Redis 锁 |
| 消息删除后提醒失效 | 使用快照标题与摘要，仍能提醒 |
| 时间精度 | 10 秒扫描，最多延迟约 10 秒 |
| 提醒过多 | 列表上限 100，单次投递上限 100 |
