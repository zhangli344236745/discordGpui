# Proposal

## Why

群组目前只有固定三档角色，管理员权限写死。群主无法根据群规模收紧“管理员可管成员/改资料”或“成员可拉人”的能力。

## What Changes

- 群组新增三个权限位：
  - 管理员可管理成员；
  - 管理员可修改群名与公告；
  - 普通成员可添加成员。
- 群主可在群组信息中切换；默认全部允许，保持现有行为。
- 权限校验按开关执行；群主始终不受限。
- 群组摘要与实时更新携带权限位。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群组权限位。

## Impact

- **服务端**：`models/message.py`、`api/v1/group_dms.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/group_info.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
