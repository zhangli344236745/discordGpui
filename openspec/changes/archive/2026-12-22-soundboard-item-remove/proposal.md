# Proposal

## Why

语音音板的「收藏」与「最近播放」只能整体清空，无法单独移除某个不再需要的音效。

## What Changes

- 音板「收藏」与「最近播放」快捷项分别增加单独的 × 移除按钮：只移除该音效记录并持久化，不触发播放，不影响其他记录与网格列表。
- 新增两个单条移除纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：音板收藏与最近播放单条移除。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
