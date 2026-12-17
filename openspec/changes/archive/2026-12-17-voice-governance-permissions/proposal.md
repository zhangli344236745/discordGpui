# Proposal

## Why

语音治理目前所有参与者操作都依赖 `MANAGE_CHANNELS`，无法只授予版主静音或 Deafen 成员的权限；同时缺少真正的服务器 Deafen 状态（管理员强制关闭某成员全部远端声音），与 Discord 的语音权限/治理仍有明显差距。

## What Changes

- 权限矩阵新增 `MUTE_MEMBERS` 与 `DEAFEN_MEMBERS`（共 15 项）；旧角色已有 `MANAGE_CHANNELS` 时继续兼容。
- `PATCH /voice/{room}/participants/{identity}` 按动作校验权限：
  - `mute/unmute`、`camera_off/camera_on`、`screen_off/screen_on`：需要 `MUTE_MEMBERS` 或 `MANAGE_CHANNELS`；
  - `deafen/undeafen`：需要 `DEAFEN_MEMBERS` 或 `MANAGE_CHANNELS`；
  - `remove` 继续需要 `MANAGE_CHANNELS`；
  - 新增 `deafen/undeafen` 动作写入 `voice_participants.server_deaf`，并广播参与者更新。
- `GET /channels/{id}/voice/permissions` 返回有效 `manage_channels`、`mute_members`、`deafen_members`。
- 客户端权限矩阵/角色模板/种子同步 15 项；成员语音管理按钮按有效权限显示，新增服务器 Deafen 按钮与图标。
- 被服务器 Deafen 的客户端强制保持 Deafen（禁用全部远端声音），本地无法解除；管理员 undeafen 后恢复本地 Deafen 偏好。
- 更新 OpenSpec、文档与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音治理权限与服务端 Deafen。
- `guild-administration`：权限矩阵扩展为 15 项。

## Impact

- **服务端**：`services/permissions.py`、`models/community.py`、`api/v1/voice.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`data/seed.rs`、`net/dto.rs`、`app.rs`、`ui/voice_room.rs`、`ui/user_footer.rs`、`ui/chat/group_call_panel.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`、README 权限项数。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
