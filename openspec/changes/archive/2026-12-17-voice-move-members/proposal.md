# Proposal

## Why

语音治理已经拆出静音与 Deafen 权限，但仍缺少 Discord 的 **移动成员（Move Members）**：管理员无法把一个成员从当前语音频道移到另一个语音频道，且移出语音仍只能依赖 `MANAGE_CHANNELS`。

## What Changes

- 权限矩阵新增 `MOVE_MEMBERS`（共 16 项）；角色模板/种子授予版主与管理员允许。
- `GET /channels/{id}/voice/permissions` 增加有效 `move_members` 能力；旧 `MANAGE_CHANNELS` 继续兼容。
- `PATCH /voice/{room}/participants/{identity}`：
  - `remove` 改为需要 `MOVE_MEMBERS` 或 `MANAGE_CHANNELS`；
  - 新增 `move` 动作与 `channel_id` 参数，校验目标为同服务器的语音/Stage 频道且不同于当前频道；
  - 房间服务启用时先尝试把目标从旧 LiveKit 房间移除，再删除旧投影行；
  - 广播旧房间参与者更新，并在 `moderated` 中携带 `action=move`、`target_channel_id`。
- 客户端语音房间参与者行增加「移动」按钮（有权限时）；点击后展示同服务器其他语音/Stage 频道列表，选择后调用移动接口。
- 被移动成员收到广播后自动切换到目标语音频道并重新加入房间。
- 文档、OpenSpec、测试同步更新。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：移动语音成员与自动跟随切换。
- `guild-administration`：权限矩阵扩展为 16 项。

## Impact

- **服务端**：`services/permissions.py`、`api/v1/voice.py`、pytest。
- **客户端**：`data/models.rs`、`data/seed.rs`、`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
