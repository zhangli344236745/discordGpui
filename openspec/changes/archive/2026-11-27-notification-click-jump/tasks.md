# Tasks

## 1. 通知深链

- [x] 1.1 频道/私信通知携带 `channel:{id}` / `dm:{id}`
- [x] 1.2 terminal-notifier `-execute` 调用辅助脚本并合并通知
- [x] 1.3 启动时生成 `notification-jump.sh` 与轮询线程
- [x] 1.4 无 terminal-notifier 回退 osascript
- [x] 1.5 Render 开头应用深链，映射缺失重试
- [x] 1.6 辅助脚本单元测试

## 2. 验证与归档

- [x] 2.1 `cargo test`
- [x] 2.2 `client-e2e`
- [x] 2.3 手动执行辅助脚本，确认客户端跳转到指定私信
- [ ] 2.4 在系统弹窗允许 terminal-notifier 后点击一次真实通知（需要人工授权）
- [x] 2.5 `openspec validate notification-click-jump --strict`
