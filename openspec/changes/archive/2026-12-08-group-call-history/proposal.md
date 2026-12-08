# Proposal

## Why

私信通话有本地记录，群组通话结束后却没有任何可回看的记录；用户无法知道何时参加过哪个群组的语音/视频通话、停留了多久，也无法从记录跳回群组。

## What Changes

- `CallRecord` 扩展群组字段：`kind`、`duration_secs`、`group_id`，旧记录默认按私信处理。
- 群组通话接通时记录开始时间；离开、结束或远端结束时写入记录。
- 通话记录面板同时展示私信与群组记录：
  - 群组显示「群组 · 语音/视频 · 已接通 · 停留时长」；
  - 点击群组记录打开对应群组会话。
- 群组通话浮窗新增「记录」入口。
- 记录继续随账号快照持久化。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：群组通话记录。

## Impact

- **客户端**：`src/data/models.rs`、`src/app.rs`、`src/ui/call_history_panel.rs`、`src/ui/chat/group_call_panel.rs`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
