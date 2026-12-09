# Proposal

## Why

语音频道会话只保存在本机记录里，服务器管理员看不到使用时长、活跃用户与频道排行；语音运营缺少可量化数据。

## What Changes

- 新增 `voice_sessions` 表：
  - 服务器、频道、用户、加入/离开时间与时长。
- 语音加入/离开与 LiveKit webhook（participant_left、room_finished）写入会话记录。
- 新增 `GET /servers/{server_id}/voice/analytics?days=N`：
  - 总时长、会话数、独立用户、平均时长；
  - 每日趋势；
  - 频道 Top 5。
- 服务器设置「增长」页新增语音使用卡片与 7/30/90 天切换。
- 复制/解析 DTO 与客户端刷新逻辑。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：服务器语音使用统计。

## Impact

- **服务端**：`models/community.py`、`api/v1/voice.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`openspec validate --all --strict`。
