# Proposal

## Why

审计页只展示启动时加载的一页日志，较早记录无法继续查看；客户端也没有使用接口的 `before` 游标。

## What Changes

- 审计条目保存服务端 ID。
- 客户端审计页新增「加载更多」：按最旧条目 ID 作为 `before` 游标。
- 加载后把更早一页前插，保持时间顺序；更新 `has_more`。
- 清空日志后隐藏加载更多。
- 补接口游标测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：审计分页游标。
- `client-platform`：审计日志加载更多。

## Impact

- **服务端**：pytest（复用既有 `before` 接口）。
- **客户端**：`data/models.rs`、`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
