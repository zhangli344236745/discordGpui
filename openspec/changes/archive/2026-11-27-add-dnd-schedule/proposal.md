# Proposal

## Why

用户晚上不想被消息提示音打扰，但又不希望错过未读和来电。目前只能全局关闭提示音，或手动静音
每个频道。

## What Changes

- 通知设置新增「免打扰时段」：
  - 关闭
  - 22:00–08:00
  - 23:00–07:00
  - 00:00–09:00
- 按**本地时间**判断；命中时段时只抑制消息提示音。
- 未读、收件箱、频道角标、来电铃声不受影响。
- 选择持久化到偏好文件，并随偏好导出/导入。
- 设置页显示「当前：免打扰中 / 未生效」。

**BREAKING**：无。纯客户端行为。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充客户端免打扰时段。

## Impact

- **依赖**：新增 `libc`（读取本地小时）。
- **代码**：`src/app.rs`（枚举/判定/音效开关/偏好）、`src/data/persist.rs`、
  `src/ui/settings/pages.rs`、`README.md`、`Cargo.toml`。
- **验证**：`cargo test` 新增跨午夜边界单测；`client-e2e.sh` 不回归。
