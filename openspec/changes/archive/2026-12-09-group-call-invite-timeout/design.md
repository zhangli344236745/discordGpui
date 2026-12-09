# Design

## 服务端

- `expire_group_call_invites(now)` 扫描 `state=pending` 的邀请。
- 超过时限：
  - `state=timeout`、`responded_at=now`；
  - 查询通话与群组；
  - 写入 `notifications.create(kind="call", target_kind="group", target_id=group_id)`。
- 通知标题「未接群组通话」，正文「群组 · 发起人 的群组语音/视频通话」。
- watchdog 每轮先处理私信响铃，再处理群组邀请；已超时的邀请不会重复。
- 未额外广播 GROUP_CALL_UPDATE，客户端在下一次刷新/从通知进入时看到最新状态。

## 客户端

- `kind=call` 映射为系统通知，复用通知中心与未读计数。
- 通知目标 `group` 直接打开对应群组。

## 取舍

- 在线用户已看到邀请弹层，客户端自己的 45 秒计时仍会先触发；服务端超时主要覆盖离线与未响应场景。
- 不做每邀请单独通知文案。
