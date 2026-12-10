# Proposal

## Why

成员增长数据只能在卡片查看，管理员需要把加入/离开趋势与来源带到表格或汇报文档。

## What Changes

- 成员增长卡片新增「导出 CSV」。
- CSV 含总计、每日趋势与来源三段。
- 字段按 CSV 规则转义。
- 新增 CSV 纯函数与单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：成员增长 CSV 导出。

## Impact

- **客户端**：`net/dto.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
