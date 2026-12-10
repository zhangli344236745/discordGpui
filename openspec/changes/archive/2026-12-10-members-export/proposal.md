# Proposal

## Why

服务器成员页只能在线查看，管理员需要把成员名单、角色、禁言状态导出到表格或交接文档。

## What Changes

- 成员页搜索行新增「导出 CSV」。
- 导出当前筛选与搜索结果下的成员。
- CSV 含身份名、展示名、昵称、角色、在线、禁言原因与加入分钟。
- 字段按 CSV 规则转义。
- 新增成员 CSV 纯函数与单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：成员名单 CSV 导出。

## Impact

- **客户端**：`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
