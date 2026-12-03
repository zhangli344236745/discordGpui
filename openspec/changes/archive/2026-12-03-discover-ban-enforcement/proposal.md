# Proposal

## Why

邀请加入会检查封禁，但发现页加入没有检查，被封禁用户可以绕过封禁重新加入公开服务器，这是安全漏洞。

## What Changes

- `POST /discover/servers/{id}/join` 增加封禁检查。
- 被封禁用户返回 403 与明确文案。
- 新增 pytest 覆盖发现页绕过场景。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：发现页加入遵守封禁。

## Impact

- **服务端**：`api/v1/servers.py`、`tests/test_guild_admin.py`。
- **验证**：pytest、ruff、cargo test、client-e2e、`openspec validate --all --strict`。
