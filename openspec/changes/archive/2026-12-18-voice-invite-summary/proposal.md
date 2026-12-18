# Proposal

## Why

语音邀请面板展示好友的「已邀请」状态和最近邀请快捷项，但面板没有汇总本次会话已邀请人数，也无法清空最近邀请记录。

## What Changes

- 邀请面板标题旁显示本次会话已邀请人数（双语纯函数文案）。
- 「最近邀请」快捷区新增「清空最近」操作，清空并持久化最近邀请记录；不影响本次已邀请状态与收藏。
- 更新 OpenSpec 与 roadmap，并补充汇总文案纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音邀请面板已邀请人数汇总与最近邀请清空。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
