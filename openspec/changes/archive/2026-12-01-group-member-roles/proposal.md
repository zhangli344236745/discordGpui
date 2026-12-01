# Proposal

## Why

群组私信目前只有群主能改名、发公告、移除成员，其他成员没有任何管理能力。群组人数上限 10 人时问题不大，但缺少「管理员」角色会让群主无法分担管理，也是 `group-dm` 能力清单中的剩余缺口。

## What Changes

- 群成员新增角色：`owner`（由群主字段派生）、`admin`、`member`。
- 群主可把普通成员设为管理员，或取消管理员。
- 管理员可修改群名、编辑群公告、移除普通成员。
- 管理员不能移除群主或其他管理员，不能修改角色。
- 群成员仍可添加新成员、主动退出；群主退出时自动转交给最早加入的成员。
- 群组摘要中的成员携带角色，客户端显示「群主 / 管理员」标识。

**BREAKING**：无。成员角色为新增字段，默认 `member`。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群组成员角色。

## Impact

- **服务端**：`models/message.py`、`api/v1/group_dms.py`、Alembic 迁移。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/group_info.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
