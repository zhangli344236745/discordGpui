# Tasks

## 1. 状态与过滤

- [x] 1.1 `muted_notification_targets` 与目标 key
- [x] 1.2 `notifications()` 过滤静音来源
- [x] 1.3 `mute_notification` / `unmute_notification_target`

## 2. 持久化与 UI

- [x] 2.1 `notification-mutes-<id>.json` 读写（0600）
- [x] 2.2 每条通知「静音」操作
- [x] 2.3 「已静音」行与逐个取消

## 3. 验证

- [x] 3.1 `cargo test` 通过（静音文件往返）
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-notification-mute --strict` 通过
