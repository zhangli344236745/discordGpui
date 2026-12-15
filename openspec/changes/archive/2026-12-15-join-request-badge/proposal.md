# Proposal

## Why

开启加入审批后，管理员只能靠通知发现新申请，服务器设置侧栏没有待处理数量提示。

## What Changes

- 打开服务器设置时拉取当前服务器待处理加入申请数量。
- 服务器设置侧栏「加入申请」显示未处理数量角标。
- 收到加入申请通知时更新角标；若正停留在加入申请页则刷新列表。
- 通过/拒绝/刷新列表时同步角标数量。
- 服务器设置侧栏分类文案接入翻译。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：加入申请侧栏角标与实时刷新。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/sidebar.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
