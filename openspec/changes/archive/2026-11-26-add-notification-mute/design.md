# Design

## Context

通知目标 `NotificationTarget` 已能区分频道 / 私信 / 好友请求。收件箱的 `notifications()` 是
所有视图的统一入口，适合在这里过滤静音来源。

## Goals / Non-Goals

**Goals：** 按来源静音当前与未来通知；可恢复；多端账号本地独立。

**Non-Goals：** 服务端通知级别修改、按单条通知 id 静音、静音时长/定时恢复、跨设备同步。

## Decisions

- key 格式：
  - `channel:<服务器名>:<频道名>`（用名称而非索引，服务器重排后仍稳定）
  - `dm:<好友名>`
  - `friends`
- `notifications()` 在过滤 cleared 后再过滤 `muted_notification_targets`，所有计数自动跟随。
- UI 每条通知右侧提供「静音」，点击后立刻从列表消失；顶部出现「已静音 … ×」行，点击取消。
- 持久化：与 session 文件同目录的 `notification-mutes-<me_id>.json`（Vec<String>），
  启动水合后加载，变更时写回，0600。
- 退出登录清内存但不删文件，下次登录仍生效。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 用户忘了静音过什么 | 收件箱固定显示「已静音」行，可逐个取消 |
| 频道改名后旧 key 失效 | 静音期间改名会导致不再匹配；取消后重新静音即可 |
| 与频道通知级别的语义差异 | 说明为「收件箱静音」，不改变侧栏角标和声音 |
| 文件损坏 | 反序列化失败视为无静音，不影响启动 |
