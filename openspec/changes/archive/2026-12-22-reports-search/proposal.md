# Proposal

## Why

服务器设置「举报」页只能按待处理/全部筛选，举报较多时无法按举报人、原因或补充说明快速定位。

## What Changes

- 举报页筛选栏新增「搜索举报」输入框，按举报人、原因或补充说明不区分大小写过滤当前状态筛选下的举报。
- 无匹配时显示「没有匹配的举报」；解决、删除、驳回、升级操作仍作用于对应举报。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：举报列表关键词搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
