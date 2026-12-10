# Design

## 数据

- `event_rsvps.reminder_minutes`：默认 15，0 表示关闭。
- `event_rsvps.reminded_at`：非空表示已投递；取消报名会删除整行。
- 修改活动 `starts_at` 时把该活动所有报名行的 `reminded_at` 清空。

## 接口

- `PUT /events/{id}/rsvp` 新增可选 `reminder_minutes`（0–1440）。
- 报名/更新提醒时，若分钟数变化则清空 `reminded_at`，允许重新提醒。
- 活动输出新增 `reminder_minutes`，未报名为 0。

## 后台投递

- 每 30 秒扫描 `reminded_at` 为空且提醒分钟数 > 0 的报名。
- `remind_at = starts_at - reminder_minutes`；当前时间达到后投递。
- 通知目标优先活动频道，否则服务器第一个频道，便于点击跳转。
- 活动已结束时只标记不再投递；通知标题含活动名，正文含提醒分钟数。

## 客户端

- 报名后卡片显示「提前 15 分钟 / 提前 1 小时 / 不提醒」Chip。
- 在线调用 RSVP 接口并刷新结构；离线演示更新本地活动。
- 仅在活动未开始且已报名时展示。

## 取舍

- 不新增独立提醒表，直接扩展报名行。
- 提醒时间固定档位，避免引入日期时间选择器。
