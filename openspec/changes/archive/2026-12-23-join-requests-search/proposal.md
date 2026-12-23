# Proposal

## Why

服务器设置「加入申请」页只能按状态筛选与分页浏览，申请较多时无法快速按申请人或问答内容定位。

## What Changes

- 加入申请页筛选栏新增「搜索加入申请」输入框，按申请人名称、入群问题或回答不区分大小写过滤当前状态列表。
- 无匹配时显示「没有匹配的加入申请。」；拒绝/通过仍作用于原索引对应的申请。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：加入申请列表关键词搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
