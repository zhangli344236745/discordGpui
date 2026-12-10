# Proposal

## Why

在线成员的加入时间一直显示「刚刚加入」，且「最近加入」排序基于名称顺序；成员数据的加入元信息不准确。

## What Changes

- 成员列表接口新增：
  - `joined_rank`：按 joined_at 升序的加入顺序；
  - `joined_minutes`：加入至今分钟数。
- 客户端水合使用服务端字段，不再统一写 0，也不再按名称枚举顺序排序。
- 修正成员列表「最近加入」排序依据。
- 补充成员接口元数据测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：成员加入元数据。
- `client-platform`：成员加入时间与排序准确性。

## Impact

- **服务端**：`services/guild_admin.py`、`schemas/guild_admin.py`、pytest。
- **客户端**：`net/dto.rs`、`net/hydrate.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
