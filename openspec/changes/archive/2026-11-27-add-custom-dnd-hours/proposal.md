# Proposal

## Why

固定三个夜间预设不能覆盖午休、值班或跨时区场景；用户需要自己设置开始/结束整点。

## What Changes

- 免打扰从「预设枚举」升级为：
  - `dnd_enabled` + `dnd_start_hour` + `dnd_end_hour`
  - 预设按钮仍保留，作为快捷填充
- 设置页新增「开始时间 / 结束时间」两行，`− / +` 每次 1 小时，自动回绕 0–23。
- 开始与结束相同表示全天免打扰。
- 偏好文件新增三个字段；旧 `dnd_schedule` 字符串仍可读取迁移。

**BREAKING**：无。旧偏好自动兼容。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充免打扰自定义起止时间。

## Impact

- **代码**：`src/app.rs`、`src/data/persist.rs`、`src/ui/settings/pages.rs`、`README.md`。
- **验证**：`cargo test` 扩展跨午夜/全天边界单测；`client-e2e.sh` 不回归。
