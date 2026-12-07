# Proposal

## Why

发现页只能按成员数或时间排序，用户必须在大量服务器里自行寻找；没有基于兴趣的推荐。

## What Changes

- 新增 `GET /discover/recommended?limit=6`。
- 根据已加入服务器的分类与标签计算兴趣，排除已加入服务器。
- 评分：分类匹配 + 标签重叠 + 成员规模，返回推荐理由。
- 客户端发现页新增「为你推荐」卡片行与一键加入。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-growth`：发现页个性化推荐。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`data/models.rs`、`app.rs`、`ui/discover.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
