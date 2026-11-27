# Proposal

## Why

主题、通知、音量、显示选项只能逐项手调；换机器或重置后无法快速恢复，也不方便把一套偏好分享给
同事。需要导出/导入。

## What Changes

- 「设置 → 数据与存储」新增「偏好设置」：
  - 「导出偏好」：选择 JSON 路径，写入主题、通知、音量、显示选项
  - 「导入偏好」：选择 JSON，只覆盖文件中存在的字段
- 导出 JSON 含 `version`，字段全部可选；未知字段忽略，缺省字段不覆盖当前值。
- 音量导入后自动 clamp 到 0–100；主题立即切换。
- 不导出消息、频道、好友、令牌等隐私内容。

**BREAKING**：无。新增本地文件格式与两个按钮。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-client-resilience`：补充偏好导出/导入。

## Impact

- **代码**：`src/data/persist.rs`（`Preferences`）、`src/app.rs`（导出/导入/应用）、
  `src/ui/settings/pages.rs`、`README.md`。
- **验证**：`cargo test` 新增部分字段解析单测；`client-e2e.sh` 不回归。
