# Proposal

## Why

语音邀请面板同时列出在线与离线好友，好友较多时找在线可即时响应的对象仍需要逐个查看状态点；面板缺少「仅看在线」筛选。

## What Changes

- 邀请面板搜索框旁新增「仅看在线」筛选 chip；开启后好友列表与「最近邀请」快捷项只保留在线好友。
- 新增筛选纯函数 `invite_friend_visible(online, name, query, online_only)` 并补充测试。
- 空态区分「没有匹配的好友」与「暂无在线好友」；补充英文文案与 OpenSpec/roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音邀请面板仅看在线筛选。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
