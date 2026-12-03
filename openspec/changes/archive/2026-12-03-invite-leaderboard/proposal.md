# Proposal

## Why

邀请分析已有邀请码维度的增长数据，但没有「谁带来的人最多」的排行。社区运营需要识别核心拉新成员。

## What Changes

- 邀请分析接口新增 `leaderboard`：按邀请创建者聚合加入人数与去重用户数，取前 10。
- 服务器设置邀请页展示前 5 名排行榜。
- 原有邀请明细与汇总字段保持不变。

**BREAKING**：无。响应新增字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-growth`：邀请排行榜。

## Impact

- **服务端**：`api/v1/invites.py`、`tests/test_invite_analytics.py`。
- **客户端**：`net/dto.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
