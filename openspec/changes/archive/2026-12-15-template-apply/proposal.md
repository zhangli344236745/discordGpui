# Proposal

## Why

模板只能用于新建服务器；已有服务器想复用成熟结构时只能手工重建分类和频道。

## What Changes

- 新增 `POST /servers/{id}/templates/apply`：按模板合并分类与频道（需 `MANAGE_SERVER`）。
- 合并策略：分类按名称匹配，频道按分类内名称去重；只补缺失项。
- 应用后累加模板使用次数并写审计日志。
- 模板详情弹层新增「应用到服务器」选择器，展示我加入的服务器。
- 成功/缺权限/失败均有提示；应用到当前服务器时刷新结构。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：模板合并到已有服务器。
- `client-server-content`：模板详情应用入口。

## Impact

- **服务端**：`schemas/guild.py`、`api/v1/servers.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/discover.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
