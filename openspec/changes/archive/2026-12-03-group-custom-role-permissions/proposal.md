# Proposal

## Why

群组自定义角色目前只是展示标签。群主无法让“运营”等角色实际承担管理成员或修改群资料，仍需逐个提升为内置管理员。

## What Changes

- 自定义角色新增两个权限位：可管理成员、可修改群名与公告。
- 群主可在角色行直接切换；服务端按内置管理员 + 自定义角色权限合并校验。
- 权限位变更实时广播。
- 标签仍保留颜色与名称。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：自定义角色权限位。

## Impact

- **服务端**：`models/message.py`、`api/v1/group_dms.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/group_info.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
