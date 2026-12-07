# Proposal

## Why

持续开麦容易泄露环境声；语音频道缺少按键说话，无法在嘈杂环境或会议中控制发言时机。

## What Changes

- 新增「按键说话（V）」偏好，持久化到本地偏好文件。
- 开启后默认静音，按住 V 临时开麦，松开立即静音。
- 输入框聚焦时不触发，避免打字误开麦。
- 开启 PTT 时自动关闭常开麦克风。
- 设置页新增开关与说明。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：按键说话。

## Impact

- **服务端**：无接口变化。
- **客户端**：`data/persist.rs`、`app.rs`、`ui/settings/pages.rs`。
- **验证**：cargo test、build-voice、client-e2e、pytest、`openspec validate --all --strict`。
