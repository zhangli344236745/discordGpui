# Proposal

## Why

Discord 语音频道支持在频道下方展示一行状态文本（例如「周五 8 点开黑」），方便服务器成员了解当前语音活动；我们目前只有文字频道的 topic 与语音人数上限，缺少语音频道状态。

## What Changes

- 权限矩阵新增 `SET_VOICE_CHANNEL_STATUS`（共 17 项），用于无需 `MANAGE_CHANNELS` 即可设置语音频道状态。
- `channels` 新增 `voice_status` 字符串（≤100 字，默认空）及迁移；频道树/频道输出返回该字段。
- 新增 `PATCH /channels/{id}/voice-status`：仅允许语音/Stage 频道，校验权限 `SET_VOICE_CHANNEL_STATUS` 或 `MANAGE_CHANNELS`，支持清空状态，写入审计并广播 `CHANNEL_UPDATE`。
- 客户端：
  - 频道菜单新增「设置语音频道状态」弹层，预填当前状态，支持清空、输入 ≤100 字、非法/过长提示与失败回滚。
  - 语音频道侧栏/收藏行在状态非空时增加第二行状态文本。
  - 语音房间标题下方展示当前语音频道状态。
- 更新文档、OpenSpec、roadmap 与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音频道状态接口、权限与广播。
- `client-server-content`：语音频道状态编辑、展示。
- `guild-administration`：权限矩阵扩展为 17 项。

## Impact

- **服务端**：`services/permissions.py`、`models/channel.py`、`schemas/message.py`、`api/v1/channels.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`data/seed.rs`、`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/channel_sidebar.rs`、`ui/channel_menu.rs`、`ui/voice_room.rs`、新增 `ui/voice_status_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
