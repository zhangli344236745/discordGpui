# Proposal

## Why

命令用量只有总数与前 3 名，看不到「最近几天的活跃度变化」；趋势比单点数字更容易判断命令是否
在被持续使用。

## What Changes

- 命令列表为每条命令返回 `usage_trend`（按天、零填充）与 `trend_days`：
  - 全部 = 最近 14 天
  - 近 7 天 = 7 点
  - 近 30 天 = 30 点
- 管理页在用量明细下绘制迷你柱状图（3px 柱、按峰值归一），并显示「峰值 N」或「暂无调用」。
- 趋势只统计当前服务器、当前时间范围内的明细。

**BREAKING**：无。仅新增响应字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充命令用量趋势。

## Impact

- **后端**：`server/app/api/v1/bots.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/dto.rs`、`src/ui/server_settings/pages.rs`、`README.md`。
- **验证**：`pytest tests/test_bots.py`、`cargo test`、`client-e2e.sh`。
