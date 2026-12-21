# Proposal

## Why

语音频道邀请私信固定为「来语音频道…一起聊」，无法附带简短说明（如“开黑缺一”“来听分享”）。

## What Changes

- 邀请面板新增「邀请附言（可选）」输入框；单人与批量邀请发送时把附言（trim、最多 200 字）追加到邀请文案第二行。
- 新增附言规范化与消息拼接纯函数测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音邀请可选附言。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
