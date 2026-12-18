# Proposal

## Why

用户收藏音效后，在音效较多的服务器中仍需要在全部音效中查找；音板面板缺少「仅看收藏」筛选开关。

## What Changes

- 音板面板搜索框旁新增「仅看收藏」筛选 chip；开启后主音效网格与「最近播放」只显示已收藏音效，「收藏」快捷区隐藏以避免重复。
- 搜索无匹配时显示「没有匹配的音效」；已开启仅看收藏但没有任何收藏时显示「暂无收藏音效，点击 ☆ 收藏」。
- 更新 OpenSpec 与 roadmap，并补充英文文案。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：音板面板仅看收藏筛选。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
