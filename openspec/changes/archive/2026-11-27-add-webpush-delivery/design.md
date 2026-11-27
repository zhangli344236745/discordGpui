# Design

## Context

通知写入通过 `notifications.create` 入 outbox；`outbox._after_commit` 在事务提交后拿到事件数据。
真正的推送应在提交后发送，失败不能回滚通知。

## Goals / Non-Goals

**Goals：** 通知提交后投递 WebPush；失效端点清理；配置缺失不影响现有流程。

**Non-Goals：** 桌面系统通知/APNs、推送点击回跳协议、重试队列、按用户免打扰过滤。

## Decisions

- `services/push.py`：
  - `enabled()`：VAPID 私钥非空且 pywebpush 可用；
  - `deliver(user_id,payload,sender=None)`：独立 DB 会话读 `UserSettings.push_endpoints`；
  - `asyncio.to_thread` 执行同步 pywebpush，避免阻塞事件循环；
  - `_send_all` 对 404/410 删除端点，其它异常保留。
- outbox：`NOTIFICATION_CREATE` + `user` scope 时，与 bus.dispatch 并列创建投递任务。
- 订阅：启用投递时校验 `keys.p256dh`/`keys.auth`；响应 delivery 区分 webpush/demo。
- 幂等：同一 endpoint 不重复保存；失败端点只在 404/410 删除。
- 客户端：本轮不改 GPUI；桌面通知需要后续接系统 API。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 第三方推送慢/阻塞 | to_thread 异步执行，不阻塞提交 |
| 无效端点累积 | 404/410 自动清理 |
| VAPID 配置错误 | 捕获异常记录日志，不影响通知落库 |
| 桌面端收不到 | 文档明确当前面向浏览器/中继 |
