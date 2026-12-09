# Proposal

## Why

通话摘要只展示参与者姓名，看不到每个人实际参与了多久；群组通话中有人中途离开时，无法回顾其停留时长。

## What Changes

- 私信与群组通话摘要的参与者增加 `duration_secs`。
- 私信：已接通/挂断按通话时长记录；拒接/超时为 0。
- 群组：按每位成员 `joined_at → left_at/结束` 计算个人停留时长。
- 客户端摘要卡片在参与者名称后显示个人时长。
- 参与者仍可点击打开资料卡。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：通话摘要参与者时长。

## Impact

- **服务端**：`services/calls.py`、`api/v1/group_dms.py`、pytest。
- **客户端**：`src/data/models.rs`、`src/net/hydrate.rs`、`src/ui/chat/messages.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`openspec validate --all --strict`。
