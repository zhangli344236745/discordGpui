# Proposal

## Why

语音邀请发送成功后，好友行仍显示普通「发送邀请」，用户无法在面板中确认本次语音会话里哪些好友已经邀请过，也不能区分发送中/已邀请/已在频道状态。

## What Changes

- 新增当前语音会话已邀请好友集合：成功发送邀请后标记该好友，好友行显示「已邀请」；状态优先级为 已在频道 > 正在发送 > 已邀请 > 发送邀请。
- 离开语音、切换语音频道或重置会话时清空已邀请标记；最近邀请记录保持不变。
- 抽取邀请动作文案纯函数并补充单元测试，补充英文文案与 OpenSpec/roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音邀请好友行发送历史状态展示。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
