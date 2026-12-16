# Proposal

## Why

加入申请列表一次最多返回 200 条且客户端全部渲染；申请多时加载慢，也无法继续加载更多。

## What Changes

- 新增 `GET /servers/{id}/join-requests/page`：按状态过滤、`before` 游标、`limit`（1–50），返回 `items`、`has_more`、`total`。
- 客户端加入申请页每页加载 20 条，提供「加载更多」。
- 待处理角标/总数改用分页接口的 `total`，不再拉取全部申请。
- 「全部通过」仅在已加载全部待处理申请时显示。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：加入申请分页接口。
- `client-server-content`：加入申请分页加载与角标总数。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
