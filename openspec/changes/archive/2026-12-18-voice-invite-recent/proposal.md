# Proposal

## Why

语音邀请面板每次都需要重新搜索/查找好友，无法快速重复邀请刚刚邀请过的人。

## What Changes

- 新增持久化偏好 `voice_recent_invites`（最多 8 位好友名，按最近邀请倒序、去重）。
- 成功发送语音邀请后记录该好友；邀请面板展示「最近邀请」快捷项（最多 5 位），点击可直接再次发送邀请。
- 偏好加载/快照保存/演示重置清理最近邀请；离开语音保留最近记录。
- 更新 OpenSpec 与 roadmap，并补充最近邀请纯函数与偏好往返测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音邀请面板最近邀请记录与快捷再次邀请。

## Impact

- **服务端**：无接口变更。
- **客户端**：`data/persist.rs`、`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
