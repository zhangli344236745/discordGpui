# Proposal

## Why

通话记录与语音频道记录只能在面板查看，无法导出到表格或留存；排查与个人统计需要 CSV。

## What Changes

- 通话记录面板新增「导出 CSV」。
- 语音记录面板新增「导出 CSV」。
- CSV 含好友/群组、类型、方向、结果、时长、时间；语音记录含服务器、频道、加入时间、时长。
- 导出成功/失败在面板内显示提示。
- 新增纯函数与转义测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：通话/语音记录导出。

## Impact

- **客户端**：`data/export.rs`、`app.rs`、`ui/call_history_panel.rs`、`ui/voice_history_panel.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
