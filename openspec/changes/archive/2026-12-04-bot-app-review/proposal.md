# Proposal

## Why

Bot 应用目前由开发者直接切换 `published` 上架，没有审核、分类和上架记录，应用目录无法作为商业生态运营。

## What Changes

- 应用新增分类、官网、审核状态（draft/pending/approved/rejected）、审核意见与审核时间。
- 开发者必须提交审核；平台管理员通过邮箱白名单识别，审核通过后应用才进入目录。
- 新增审核记录表，保留每次审核决定；审核结果通过通知发送给开发者。
- 兼容旧契约：`PATCH /apps/{id}` 的 `published=true` 转为送审，`false` 转为下架。
- 客户端新增「开发者」与「应用审核」设置页。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：应用目录审核与开发者工作台。

## Impact

- **服务端**：`models/integration.py`、`deps.py`、`schemas/user.py`、`api/v1/bots.py`、`api/v1/users.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/settings/*`、`i18n.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
