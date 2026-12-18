# Proposal

## Why

活动卡片只能查看或加入，无法快速把活动时间、地点、发起人与描述分享给站外好友；活动卡片的相对时间标签在英文界面也仍显示中文。

## What Changes

- 新增活动摘要分享文案纯函数（中英文），包含标题、状态、时间、地点、发起人、时长与非空描述；活动相对时间标签按语言本地化。
- 活动卡片新增「复制活动信息」图标按钮，写入系统剪贴板并写活动提示。
- 更新 OpenSpec 与 roadmap，并补充中英文摘要与时间标签纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：活动信息复制分享与双语时间标签。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
