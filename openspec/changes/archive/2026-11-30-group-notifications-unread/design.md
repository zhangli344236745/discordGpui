# Design

## Context

通知系统已有 `notifications.create` 与用户事件；客户端通知目标支持频道/私信/好友。
群消息事件到达时客户端只做本地未读 +1，长时间或漏事件会与服务端不一致。

## Goals / Non-Goals

**Goals：** 群消息产生通知；点击通知打开群；未读与服务端一致。

**Non-Goals：** 群免打扰、@提醒细分、通知聚合、WebPush 去重。

## Decisions

- **通知复用 dm 类别**：kind=`dm`（私信筛选包含群），target_kind=`group`；
  标题为群名，正文 `作者: 内容`，actor 为发送者（自动排除自己）。
- **单群摘要接口**：`GET /group-dms/{id}` 返回与列表一致的 summary（含精确 unread），
  用于事件驱动的未读校准。
- **客户端事件**：非当前群的 `GROUP_DM_MESSAGE_CREATE` 不再本地 +1，调用单群摘要覆盖；
  失败时保留旧数据，不阻塞 UI。
- **通知目标**：`NotificationTarget::Group { id, name }`，打开时调用 `open_group`；
  服务器筛选对群通知始终可见。
- **已读**：打开群调用 read；服务端按 last_read 计算未读，摘要立即反映。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 每条消息一次摘要请求 | 仅非当前群触发，单请求轻量；后续可合并 |
| 通知过多 | 每条消息都会通知（与私信一致），后续可加免打扰 |
| 目标群已解散 | 打开失败/群不存在时列表刷新，不崩溃 |
| 通知标题为空 | 群名创建时持久化，不会为空 |
