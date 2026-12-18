# Proposal

## Why

语音房间音板面板直接平铺全部服务器音效，音效较多时难以快速找到目标音效。

## What Changes

- 音板面板新增「搜索音效」输入框，按音效名称不区分大小写过滤，输入变化即时刷新。
- 过滤后保留原音效索引以正确播放；无匹配时显示「没有匹配的音效」，服务器无音效时保留原提示。
- 更新 OpenSpec 与 roadmap，并补充匹配纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音房间音板面板音效搜索过滤。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
