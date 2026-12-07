# Proposal

## Why

轮班历史只能逐条查看，无法知道谁承担了多少值班时长，也无法核对排班公平性。

## What Changes

- 新增值班时长统计接口，按成员聚合窗口内的实际值班分钟。
- 当前班次只统计已过去的时间，避免虚增未来时长。
- 客户端新增 7/30/90 天统计卡片、条形对比与总时长。
- 修复自动审核页底部节假日/值班卡片未挂载到页面布局的问题。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班时长统计。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
