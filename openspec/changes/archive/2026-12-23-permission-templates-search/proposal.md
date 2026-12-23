# Proposal

## Why

服务器权限页的已保存权限模板列表只能逐条浏览，模板版本较多时无法按名称或创建者快速定位。

## What Changes

- 权限模板列表上方新增「搜索权限模板」输入框，按模板名称或创建者不区分大小写过滤。
- 无匹配时显示「没有匹配的权限模板。」；对比、应用、删除仍作用于原索引对应的模板。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：权限模板列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
