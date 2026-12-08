# Design

## 事件

`service_incidents`：started_at、ended_at、detail。

- 整体 operational → degraded：创建事件并通知；
- degraded 持续：不重复通知；
- degraded → operational：关闭事件并通知恢复。

## 通知对象

`PLATFORM_ADMIN_EMAILS` 命中的非 Bot 用户，通知类型 `sla_alert`。

## 客户端

SLA 卡片显示最近 5 次降级：时间、组件、时长/进行中。

## 取舍

- 以整体状态为准，不按单组件多次通知；
- 不做短信/邮件外呼；
- 事件保留全部历史。
