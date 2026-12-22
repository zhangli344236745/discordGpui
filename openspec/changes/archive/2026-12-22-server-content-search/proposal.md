# Proposal

## Why

服务器设置的自定义表情网格与斜杠命令列表只能逐条浏览，内容较多时无法快速定位某个表情或命令。

## What Changes

- 表情设置页新增「搜索表情」输入框，按表情名称不区分大小写过滤，保留原索引以确保删除命中正确表情。
- 斜杠命令页「现有命令」新增「搜索命令」输入框，按命令名、描述或回复模板过滤，保留原索引以确保删除命中正确命令。
- 无匹配时分别显示「没有匹配的表情」与「没有匹配的命令」。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：服务器表情与斜杠命令列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
