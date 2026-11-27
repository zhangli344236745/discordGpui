# Proposal

## Why

主题「跟随系统」此前只在启动/手动切换时读取一次窗口外观；系统在运行中切换深浅色时界面不会更新，
审计把它列为 P3 待验证项。

## What Changes

- 窗口创建时订阅 `observe_window_appearance`：
  - 仅当主题为「跟随系统」时重新计算 `window.appearance()`；
  - 同步自定义色板（`palette::set_light`）与 gpui-component 主题（`Theme::change`）。
- 订阅句柄保存在 `DiscordApp`，窗口存活期间持续生效；显式选择深色/浅色时回调不做事。
- 启动流程保持不变：偏好文件中的主题在首帧通过 `pending_theme` 应用，
  因此「跟随系统」在启动时也能取到当前外观。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

（无）

### New Capabilities

- `client-appearance`：客户端主题选择与系统外观跟随。

## Impact

- **客户端**：`src/app.rs`（订阅、字段、初始化）。
- **验证**：`cargo test`、`client-e2e`、手动切换系统外观（macOS 外观设置）。
- **文档**：`docs/functional-gaps.md`。
