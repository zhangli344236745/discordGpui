# Proposal

## Why

邀请面板的「最近邀请」只能整体清空，无法移除某一位不再需要快捷邀请的好友。

## What Changes

- 最近邀请 chips 增加单独的移除按钮（×）；点击只移除该好友并持久化，不影响其他最近邀请与本次已邀请状态。
- 新增纯函数移除逻辑与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：最近邀请记录单条移除。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
