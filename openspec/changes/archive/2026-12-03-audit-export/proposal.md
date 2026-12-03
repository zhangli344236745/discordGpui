# Proposal

## Why

审计页只能在线查看，管理员无法留存或交给合规审查。需要把当前筛选结果导出为 CSV。

## What Changes

- 审计页新增「导出 CSV」按钮。
- 导出当前筛选后的日志（全部或某一类别）。
- 列：序号、类别、操作者、操作、详情；带 BOM 与标准 CSV 转义。
- 成功/失败在审计页内提示。
- 纯客户端实现，无后端改动。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：审计日志导出。

## Impact

- **客户端**：`data/export.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
