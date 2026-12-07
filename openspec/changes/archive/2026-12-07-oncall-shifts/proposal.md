# Proposal

## Why

单一下值班联系人无法覆盖跨天/跨周轮班；多人团队需要按时间区间安排负责人，避免长期只有一个人接收举报。

## What Changes

- 新增值班轮班表，按时间区间指定负责人。
- 当前轮班优先于服务器兜底值班人；无轮班时回落。
- 轮班必须由服务器成员担任，区间不重叠，单次最长 30 天。
- 举报通知使用解析后的当前值班人。
- 客户端新增轮班列表、添加与删除。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班轮班表。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild_admin.py`、`services/oncall.py`、`api/v1/servers.py`、`api/v1/compliance.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
