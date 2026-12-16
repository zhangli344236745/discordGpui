# Proposal

## Why

模板统计只有总次数和近 30 天次数，无法区分「创建服务器」与「合并应用」，也看不到主要使用者。

## What Changes

- 统计接口新增 `by_kind`（create/apply）与 `top_users`（最多 5 位，按次数降序）。
- 统计计算改为一次查询后在内存聚合，避免逐模板多次查询。
- 模板页在有使用记录时展示创建/应用次数与 Top 3 使用者。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：模板统计类型分布与 Top 使用者。
- `client-server-content`：模板页统计明细展示。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
