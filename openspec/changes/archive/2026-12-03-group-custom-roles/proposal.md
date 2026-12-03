# Proposal

## Why

群组目前只有群主/管理员/成员三档，成员无法获得自定义身份标签。社区运营常用“内测”“赞助者”等标签区分成员。

## What Changes

- 新增群组自定义角色标签：名称 + 颜色，最多 10 个。
- 群主可创建/删除角色，并给成员循环分配标签。
- 群组摘要返回角色列表与成员标签 ID，实时更新。
- v1 标签只用于展示，不改变群主/管理员权限。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群组自定义角色标签。

## Impact

- **服务端**：`models/message.py`、`api/v1/group_dms.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/group_info.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
