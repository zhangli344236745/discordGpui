# Proposal

## Why

关键词、链接与提及规则都无法限制短时间内的消息刷屏；频道慢速模式只作用于单频道且对所有人生效，缺少服务器级的按成员频率规则。

## What Changes

- 自动审核新增 `rate` 触发条件。
- 规则可配置 `rate_limit`（消息条数）与 `rate_window_seconds`（时间窗）。
- 统计同一成员在服务器内、时间窗内未删除的消息数，达到上限触发 `block` / `warn`。
- 编辑消息不触发频率规则；试跑接口没有作者上下文时跳过。
- 客户端自动审核页新增「消息频率」与条数/时间窗输入。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：自动审核新增跨消息频率规则。

## Impact

- **服务端**：`schemas/community.py`、`api/v1/moderation.py`、`services/automod.py`、`api/v1/messages.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
