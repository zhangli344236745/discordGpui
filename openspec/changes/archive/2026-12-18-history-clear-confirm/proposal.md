# Proposal

## Why

通话记录与语音频道记录的「清空」按钮点击即删除：通话记录会清空全部本机历史，语音记录会清空当前服务器/频道历史，误触后无法恢复。

## What Changes

- 通话记录与语音记录面板的清空操作改为两步确认：首次点击进入确认态，显示「确认清空」与「取消」。
- 确认后才执行原清空逻辑；取消、关闭/重新打开面板后退出确认态。
- 补充英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：通话记录与语音记录清空二次确认。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/call_history_panel.rs`、`ui/voice_history_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
