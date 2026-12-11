# Proposal

## Why

服务端审计只返回 `detail` 字符串，客户端一律显示动作为「操作」，信息层次差且搜索不精准。

## What Changes

- 水合时把 `detail` 按 ` / ` 拆为动作与详情。
- 无分隔符时整段作为动作，详情为空。
- 审计页、搜索与导出沿用拆分后的字段。
- 不新增接口。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：审计动作与详情拆分。

## Impact

- **客户端**：`net/hydrate.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
