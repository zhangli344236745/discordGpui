# Proposal

## Why

应用历史模板前看不到会改变哪些角色与频道，容易误覆盖当前配置。

## What Changes

- 新增模板与当前权限的差异接口。
- 返回新增/缺失角色、权限状态变化与频道覆盖变化。
- 客户端版本列表新增「对比当前」，展示差异明细。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：权限模板版本对比。

## Impact

- **服务端**：`api/v1/members.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
