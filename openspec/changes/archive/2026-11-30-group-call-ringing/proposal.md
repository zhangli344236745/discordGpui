# Proposal

## Why

群通话目前只有标题栏状态：其他群的成员在别的会话里不知道有来电，容易错过。需要来电邀请浮层与铃声。

## What Changes

- 客户端收到其他群的 `GROUP_CALL_START` 时：
  - 保存邀请并显示右上角「群组来电」浮层（发起人、群名、参与人数）；
  - 非免打扰时循环播放来电铃声；
  - 「加入」打开群聊并直接加入通话；「忽略」关闭浮层与铃声。
- `GROUP_CALL_UPDATE` 更新邀请人数；`GROUP_CALL_END` 自动关闭邀请。
- 打开对应群聊时自动清除该群邀请。

**BREAKING**：无。复用现有群通话事件。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：群通话来电邀请。

## Impact

- **客户端**：`ui/group_call_invite.rs`、`app.rs`。
- **验证**：`cargo test`、client-e2e。
