# Proposal

## Why

上一轮的偏好导出/导入解决了“手动迁移”，但在线模式的偏好仍不会自动持久化：重启后主题、音量、
通知开关回到默认，导入结果也留不住。

## What Changes

- 每个账号一个 `preferences-<用户 id>.json`，与 session 文件同目录、0600。
- 登录后加载并应用偏好；主题因需要 Window，延迟到首帧应用。
- 每帧比较偏好 JSON，只有变化才写盘（避免逐键 IO）。
- 导入偏好后会自然落入自动保存；导出/导入仍然是显式迁移入口。
- 退出登录清空基线，避免下个账号复用。

**BREAKING**：无。纯客户端本地状态。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-client-resilience`：补充偏好自动保存与跨重启恢复。

## Impact

- **代码**：`src/app.rs`（读写、加载、逐帧自动保存、首帧主题）、`README.md`。
- **验证**：`cargo test` 新增偏好文件往返单测；`client-e2e.sh` 不回归。
