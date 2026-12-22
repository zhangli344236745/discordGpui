# Proposal

## Why

开发者页的「我的应用」与平台管理员的「待审队列」只能逐条浏览，应用较多时无法快速定位目标应用。

## What Changes

- 开发者页「我的应用」新增「搜索我的应用」输入框，按名称或描述不区分大小写过滤，保留原索引以确保送审/下架/分析操作命中正确应用。
- 应用审核页「待审队列」新增「搜索待审应用」输入框，按名称、描述或开发者名称过滤。
- 无匹配时分别显示「没有匹配的应用」与「没有匹配的待审应用」。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-bots`：开发者我的应用与待审应用队列搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
