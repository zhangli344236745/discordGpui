# Proposal

## Why

服务器 Deafen 已经能强制生效，但管理员「静音成员」仍只是把投影里的 `mic` 改成 false：被静音的成员可以自行重新打开麦克风，客户端也无法区分自己的本地静音与管理员强制静音，治理语义不完整。

## What Changes

- `voice_participants` 新增 `server_muted` 布尔字段（默认 false）与迁移；`/voice/join`、参与者列表与 `VOICE_STATE_UPDATE` 返回。
- 管理员 `action=mute` 写入 `server_muted=true` 且 `mic=false`；`action=unmute` 清除 `server_muted`。RoomService 仍同步调用（启用时），失败回退逻辑保持。
- `PUT /voice/{room}/me` 在 `server_muted=true` 时忽略本人 `mic=true`，只更新本地偏好无权清除管理员静音。
- 客户端记录 `voice_server_muted` 并计算有效麦克风 `mic_on && !server_muted`：
  - 引擎与状态上报使用有效麦克风；被服务器静音时本人点击麦克风按钮只提示、不解除。
  - 管理员解除后恢复本人本地麦克风偏好并重新同步。
  - 语音房间/底栏/头部/Stage 麦克风图标使用有效状态；参与者列表显示服务器静音标记。
- 文案、文档、OpenSpec 与测试同步更新。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：服务器静音强制状态与客户端展示。

## Impact

- **服务端**：`models/community.py`、`api/v1/voice.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`data/models.rs`、`app.rs`、`ui/voice_room.rs`、`ui/user_footer.rs`、`ui/chat/header.rs`、`ui/stage.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
