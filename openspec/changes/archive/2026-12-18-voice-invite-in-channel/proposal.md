# Proposal

## Why

语音邀请面板会把已经连接在当前语音频道的好友也显示为可邀请并允许发送邀请，既产生噪音又可能重复打扰对方。

## What Changes

- 邀请面板根据当前语音参与者识别已在频道的好友：行内状态显示「已在频道」，不再显示发送入口样式；点击仍由方法拦截。
- `invite_friend_to_voice` 增加已在当前语音频道校验，直接返回并提示「该好友已在当前语音频道」，包括从最近邀请快捷项触发的情况。
- 补充成员匹配纯函数测试、英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音邀请面板已在频道好友状态与重复邀请拦截。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
