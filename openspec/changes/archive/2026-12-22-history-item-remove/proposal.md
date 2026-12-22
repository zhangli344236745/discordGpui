# Proposal

## Why

语音频道会话记录与通话记录只能整体清空，无法单独删除某条不需要保留的记录。

## What Changes

- 语音记录面板每条记录增加删除按钮，只移除该条本地记录并持久化。
- 通话记录面板每条记录增加删除按钮（与点击记录发起通话区域分离），只移除该条本地记录并持久化。
- 新增两个单条移除纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音与通话历史单条移除。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_history_panel.rs`、`ui/call_history_panel.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
