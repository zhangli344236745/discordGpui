# Proposal

## Why

语音记录面板只能按加入时间倒序展示；用户想找出停留最久的频道或会话时无法切换排序。

## What Changes

- 新增语音记录排序枚举 `VoiceHistorySort`（最新在前 / 停留最长）与排序纯函数。
- 语音记录面板新增排序 chips；列表与 CSV 导出沿用当前排序结果。
- 补充中英文文案、纯函数测试、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音记录按加入时间或停留时长排序。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_history_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
