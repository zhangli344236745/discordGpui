# Proposal

## Why

语音房间参与者列表较长时无法快速定位某位成员；现有列表没有搜索过滤入口。

## What Changes

- 语音房间面板新增「搜索参与者」输入框，按参与者名称不区分大小写过滤（含本人行）；无匹配时显示「没有匹配的参与者」。
- 新增名称匹配纯函数与测试；输入变化即时刷新。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音房间参与者搜索过滤。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
