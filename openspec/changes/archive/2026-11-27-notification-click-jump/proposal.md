# Proposal

## Why

系统通知已经能弹出，但点击后不会打开对应的频道或私信；用户收到提醒后仍要手动找会话。

## What Changes

- 通知携带深链目标：
  - 频道消息 → `channel:{channel_id}`；
  - 私信 → `dm:{dm_id}`。
- 优先使用 `terminal-notifier`（已安装时）：
  - `-execute` 调用辅助脚本，把目标原子写入 `jump-request` 并激活客户端窗口；
  - `-group` 按会话合并通知。
- 未安装 terminal-notifier 时回退现有的 `osascript display notification`（无点击行为）。
- 客户端启动时生成 `notification-jump.sh`（0755），并启动 400ms 轮询线程；
  点击写入的目标在下一帧 Render 中应用：
  - 频道：切换到所属服务器/频道、重置会话、按未读定位；
  - 私信：调用 `open_dm` 打开对应会话。
- 无法解析的目标（会话尚未同步）保留到下一帧重试；非法目标直接丢弃。

**BREAKING**：无。通知权限与 terminal-notifier 都是可选的。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：通知点击深链跳转。

## Impact

- **客户端**：`src/app.rs`。
- **文档**：`docs/operations.md`、`docs/functional-gaps.md`。
- **验证**：`cargo test`（新增辅助脚本测试）、`client-e2e`、手动运行辅助脚本确认跳转。
