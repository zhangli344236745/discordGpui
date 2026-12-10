# Proposal

## Why

成员列表默认按角色/在线分组排列，管理员无法快速找到最近加入的成员；需要按加入顺序查看。

## What Changes

- 成员条目新增 `joined_rank`，由服务端成员列表顺序（joined_at 升序）填充。
- 成员页新增「默认排序 / 最近加入」切换。
- 「最近加入」按加入顺序倒序排列，并保留搜索与角色筛选。
- 旧快照缺少字段时默认 0，不影响使用。
- 补充 i18n 文案与单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：成员列表按最近加入排序。

## Impact

- **客户端**：`data/models.rs`、`data/persist.rs`、`data/seed.rs`、`net/hydrate.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
