# Proposal

## Why

邀请只有累计 `uses`，无法知道谁通过哪条邀请加入、近 7 天增长如何；服务器运营者看不到邀请效果。

## What Changes

- 新增 `invite_uses` 表，成员通过邀请首次加入时记录邀请码、服务器与用户。
- 新增 `GET /servers/{id}/invite-analytics`：累计加入、去重用户、近 7 天、按邀请码的加入/去重/创建者/最近加入。
- 服务器设置「邀请」页新增增长卡片，展示汇总与各邀请码表现。
- 重复接受同一邀请不重复计数。

**BREAKING**：无。新表与新接口为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-growth`：邀请使用追踪与增长分析。

## Impact

- **后端**：`models/moderation.py`、`invites.py`、Alembic `s1d2e3f4a5b6`。
- **客户端**：DTO/API、邀请设置页。
- **验证**：pytest、ruff、cargo test、client-e2e。
