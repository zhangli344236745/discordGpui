# Proposal

## Why

平台管理员的服务器审核页「待审队列」只能逐条浏览，申请较多时无法快速定位目标服务器。

## What Changes

- 服务器审核页「待审队列」新增「搜索待审服务器」输入框，按服务器名称、描述或所有者名称不区分大小写过滤。
- 无匹配时显示「没有匹配的待审服务器。」；通过/拒绝仍作用于原索引对应的服务器。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-bots`：待审服务器队列搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
