# Proposal

## Why

音板面板只能平铺并搜索全部音效，无法收藏常用音效或快速找到刚刚播放过的音效。

## What Changes

- 新增持久化偏好 `soundboard_favorites`（音效 ID 列表）与 `soundboard_recent`（最近播放音效 ID，去重、最多 5 个）。
- 音板面板每个音效提供 ☆/★ 收藏切换；面板顶部新增「收藏」与「最近播放」快捷区，点击直接播放并保留原音效索引。
- 播放音效成功启动时记录最近播放；收藏与最近播放随偏好保存/恢复，并受搜索词过滤。
- 更新 OpenSpec 与 roadmap，并补充收藏切换、最近播放去重与偏好往返测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：音板音效收藏与最近播放快捷区。

## Impact

- **服务端**：无接口变更。
- **客户端**：`data/persist.rs`、`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
