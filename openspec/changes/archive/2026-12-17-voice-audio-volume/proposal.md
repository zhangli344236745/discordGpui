# Proposal

## Why

设置里的「输出音量」目前只影响系统提示音，语音消息与音板播放仍使用默认音量；音板也没有独立的静音与音量控制，和 Discord 的音频播放控制不一致。

## What Changes

- 语音消息播放（`play_remote_controlled`）应用 `output_volume`（0–100），通过 ffplay `-volume` 生效。
- 音板播放（本端与远端）应用本地音板音量：`muted ? 0 : output_volume × soundboard_volume / 100`。
- 新增持久化偏好 `soundboard_muted`、`soundboard_volume`（默认 100）。
- 设置 → 声音与视频新增「音板音量」滑杆与「音板静音」开关；语音房间音板面板提供快捷静音与音量 ±5 控件。
- 更新文档、OpenSpec、roadmap 与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音消息/音板播放音量与音板本地静音。

## Impact

- **服务端**：无接口变更。
- **客户端**：`ui/sound.rs`、`app.rs`、`data/persist.rs`、`ui/settings/pages.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`、`docs/voice-messages-gap.md` 可选说明。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
