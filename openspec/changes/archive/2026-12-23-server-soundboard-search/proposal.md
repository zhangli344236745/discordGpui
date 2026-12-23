# Proposal

## Why

服务器设置的音板管理页只能逐条浏览已上传音效，音效较多时无法按名称快速定位要删除的音效。

## What Changes

- 音板管理页音效列表新增「搜索音效」输入框，复用音效名称匹配规则，不区分大小写过滤。
- 无匹配时显示「没有匹配的音效」；删除仍作用于原索引对应的音效。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：服务器音板管理页音效搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
