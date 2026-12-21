# Proposal

## Why

音板收藏已支持一键清空，但「最近播放」仍只能逐条覆盖或等待自然淘汰，缺少清空入口。

## What Changes

- 音板面板「最近播放」快捷区新增「清空」操作：清空并持久化 `soundboard_recent`，隐藏最近播放区。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：音板最近播放记录清空。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
