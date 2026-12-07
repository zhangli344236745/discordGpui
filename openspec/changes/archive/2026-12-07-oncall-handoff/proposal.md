# Proposal

## Why

轮班表只决定当前负责人，但交班时双方都不会收到提醒，容易出现「上一班以为已交接、下一班不知道已开始」的空档。

## What Changes

- 后台每 30 秒扫描轮班：
  - 轮班开始时通知值班人；
  - 轮班结束时通知本人；
  - 结束后向当前解析出的下一班发送交接提醒。
- 轮班记录新增开始/结束通知时间，保证只通知一次。
- 下一班解析复用轮班优先、兜底值班人回落的规则。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班交接提醒。

## Impact

- **服务端**：`models/guild.py`、`services/oncall_handoff.py`、`main.py`、迁移、pytest。
- **客户端**：无接口变化。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
