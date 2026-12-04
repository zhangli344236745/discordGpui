# Proposal

## Why

自动审核对所有成员一视同仁，管理员或可信角色也会被关键词、链接、频率规则拦截，运营时需要手动调整规则或反复解禁。

## What Changes

- 自动审核规则新增 `exempt_role_ids` 角色豁免列表。
- 拥有任一豁免角色的成员跳过该规则扫描，其他规则仍正常生效。
- 创建/更新规则时校验角色属于当前服务器，最多 20 个。
- 客户端自动审核页新增豁免角色选择 chips。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：自动审核角色豁免。

## Impact

- **服务端**：`schemas/community.py`、`api/v1/moderation.py`、`services/automod.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
