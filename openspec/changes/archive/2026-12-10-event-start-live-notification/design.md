# Design

## 数据

- `event_rsvps.start_notified_at`：非空表示已投递开始通知。
- 取消报名删除整行；修改活动开始时间清空 `reminded_at` 与 `start_notified_at`。

## 投递

- 每 30 秒与开始前提醒同批扫描。
- 条件：`start_notified_at` 为空、`starts_at <= now`、活动开始不超过 1 天。
- 活动仍在时长内才创建通知；已结束只标记。
- 通知 kind=`reminder`，目标频道便于点击跳转。
- 与提醒分钟数无关：选择「不提醒」的报名仍会收到开始通知。

## 取舍

- 不新增独立通知表，复用报名行标记。
- 开始通知只发一次，不做重复提醒。
