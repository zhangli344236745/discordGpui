# Proposal

## Why

自动审核目前只支持关键词，无法处理钓鱼链接、外链广告和批量 @ 提及刷屏，是审核与安全能力的主要缺口。

## What Changes

- 自动审核规则新增触发条件：`keyword`、`link`、`mention_spam`。
- 链接规则支持允许域名白名单与单条消息链接数量上限。
- 提及规则支持单条消息提及人数上限。
- 关键词规则允许先创建空规则，再添加关键词；更新时仍拒绝空关键词。
- 客户端自动审核页新增触发条件切换与对应配置输入。
- 规则命中仍复用 `block` / `warn` 动作与试跑接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：自动审核触发条件扩展。

## Impact

- **服务端**：`models/moderation.py`、`schemas/community.py`、`api/v1/moderation.py`、`services/automod.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
