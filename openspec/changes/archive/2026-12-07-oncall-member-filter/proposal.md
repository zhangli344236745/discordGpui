# Proposal

## Why

历史轮班按时间倒序混合所有成员，复盘个人值班时长或交接争议时需要逐条查找。

## What Changes

- 值班历史接口新增 `user_id` 过滤。
- 客户端历史视图新增「全部」与成员筛选 chips。
- 切换筛选时重置分页并重新加载。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班历史按成员筛选。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
