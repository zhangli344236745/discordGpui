# Proposal

## Why

音板播放目前完全由客户端直接通过 LiveKit 数据通道广播，没有权限位与服务端校验：无法禁止某角色或某频道使用音板，绕过客户端即可继续播放。

## What Changes

- 权限矩阵新增 `USE_SOUNDBOARD`（共 19 项），加入 `@everyone` 基线保持默认可用，角色/频道覆盖可拒绝。
- 新增 `POST /channels/{id}/soundboard/{sound_id}/play`：校验语音/Stage 频道、`CONNECT_VOICE`、`USE_SOUNDBOARD` 与音效归属，返回音效信息。
- `GET /channels/{id}/voice/permissions` 返回 `use_soundboard`；客户端据此隐藏/展示音板入口。
- 客户端播放音板前调用服务端校验，成功后广播与本地播放；403 等失败显示提示且不播放。
- 同步文档、OpenSpec、roadmap 与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：音板播放权限与服务端校验。
- `guild-administration`：权限矩阵扩展为 19 项。

## Impact

- **服务端**：`services/permissions.py`、`api/v1/soundboard.py`、`api/v1/voice.py`、pytest。
- **客户端**：`data/models.rs`、`data/seed.rs`、`net/api.rs`、`net/dto.rs`、`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
