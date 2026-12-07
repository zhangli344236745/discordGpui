# Proposal

## Why

用户只能看到名称、简介和成员数就要决定是否加入；无法预览频道结构与规则，容易加入后立刻退出。

## What Changes

- 新增 `GET /discover/servers/{id}` 详情预览，仅限已上架公开服务器。
- 返回所有者、分类/频道列表、欢迎语与规则、加入状态。
- 客户端服务器卡片新增「预览」，展开详情卡片后再加入。
- 推荐卡片加入流程保持不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-growth`：加入前服务器详情预览。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`data/models.rs`、`app.rs`、`ui/discover.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
