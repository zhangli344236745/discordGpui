# Proposal

## Why

语音频道会话记录目前只存在内存里，重启客户端就丢失；用户无法回顾之前的语音时长。私信通话记录已经随账号快照持久化，语音记录应保持一致。

## What Changes

- 新增可序列化的 `VoiceHistoryRecord`，移入共享数据模型。
- 账号快照新增 `voice_history` 字段，随 `autosave` 持久化。
- 启动加载快照时恢复语音记录，最多 30 条；旧快照缺字段时默认为空。
- 语音记录面板的行为不变，但重启后仍可查看。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音频道会话记录持久化。

## Impact

- **客户端**：`src/data/models.rs`、`src/data/persist.rs`、`src/app.rs`、`src/ui/voice_history_panel.rs`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
