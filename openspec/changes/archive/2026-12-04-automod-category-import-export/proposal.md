# Proposal

## Why

频道豁免需要逐个选择，分类下频道较多时维护成本高；规则也只能手工重建，无法在服务器间复制或备份。

## What Changes

- 自动审核规则新增 `exempt_category_ids` 分类豁免。
- 新增规则导出接口，返回可移植的规则 JSON。
- 新增规则导入接口，跳过重名规则，并自动丢弃目标服务器不存在的角色/频道/分类引用。
- 客户端自动审核页新增分类豁免 chips、导出到剪贴板、从剪贴板导入。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：分类豁免与规则导入导出。

## Impact

- **服务端**：`schemas/community.py`、`api/v1/moderation.py`、`services/automod.py`、`api/v1/messages.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
