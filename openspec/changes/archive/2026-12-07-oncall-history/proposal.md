# Proposal

## Why

值班页面只展示未来安排，无法追溯谁在什么时间值过班，交接争议与复盘缺少依据。

## What Changes

- 新增值班历史接口，按结束时间倒序分页返回已结束轮班。
- 客户端值班视图新增「历史」，支持加载更多。
- 历史记录包含成员、起止时间与备注。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班历史归档。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
