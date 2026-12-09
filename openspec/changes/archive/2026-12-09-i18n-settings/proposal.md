# Proposal

## Why

第一批只覆盖聊天、语音与通话；设置页正文仍以中文为主，切换到 English 后页面标题、开关说明、设备与音量行大多没有翻译。

## What Changes

- 在设置页通用组件层接入翻译：
  - `shell` 页面标题与说明；
  - `group` 分组标题；
  - `toggle_row` 开关标题与描述；
  - `info_row`、`device_row`、`volume_row` 标签；
  - `small_button` 文本按钮。
- 新增设置页常用英文词典（约 110 条）。
- 设备缺省提示按语言显示。
- 新增 `DISCORD_OPEN_SETTINGS=1` 调试入口，client-e2e 在英文界面直接渲染设置页。
- 保留未覆盖字符串回退中文。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：设置页英文化（第二批）。

## Impact

- **客户端**：`src/i18n.rs`、`src/ui/settings/pages.rs`、`src/ui/widgets.rs`、`src/app.rs`、`scripts/client-e2e.sh`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（英文设置页）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
