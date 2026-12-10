# Proposal

## Why

活动结束后管理员需要把报名与签到情况带到表格或复盘文档；当前只能在客户端查看签到人数，无法导出明细。

## What Changes

- 活动报名列表接口新增 `checked_in` 与 `checked_in_at`。
- 客户端活动卡片新增「导出出席 CSV」：
  - 拉取当前活动全部报名成员；
  - 导出用户 ID、显示名、是否签到、签到时间、报名时间；
  - 字段按 CSV 规则转义。
- 离线演示活动不显示导出入口。
- 新增 CSV 纯函数与接口测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：活动出席明细包含签到信息。
- `client-platform`：活动出席 CSV 导出。

## Impact

- **服务端**：`api/v1/events.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/events_panel.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
