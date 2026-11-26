# Proposal

## Why

命令用量只有「全部时间」一个口径，无法回答「最近一周谁还在用这个命令」。老命令的历史总数会
掩盖近期活跃度。

## What Changes

- `GET /servers/{id}/commands` 增加 `range_days` 查询参数（0/7/30…，上限 3650）：
  - 只统计该时间段内的 `command_usages` 明细
  - 总次数、最近时间、用户/频道前 3 都按范围收窄
  - 自定义命令在范围模式下不再回退旧 `use_count`，避免混入范围外数据
- 管理页增加「统计范围：全部 / 近 7 天 / 近 30 天」筛选，切换后重新拉取。
- 纯内置命令同样支持范围统计。

**BREAKING**：无。新增可选查询参数。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充命令用量按时间段筛选。

## Impact

- **后端**：`server/app/api/v1/bots.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/api.rs`、`src/app.rs`、`src/ui/server_settings/pages.rs`、`README.md`。
- **验证**：`pytest tests/test_bots.py`、`cargo test`、`client-e2e.sh`。
