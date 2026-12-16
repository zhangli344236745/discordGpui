# Proposal

## Why

服务器概览只能设置是否开启加入审批；管理员要看有多少待处理申请或进入处理页，必须先找到侧栏分类。

## What Changes

- 打开服务器设置时静默拉取的待处理申请同时用于概览卡片。
- 概览新增「待处理加入申请」卡片：显示数量、前 3 位申请人或空状态。
- 有待处理申请时显示「查看加入申请」按钮，直达加入申请页。
- 清除切换服务器时的旧申请列表。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：服务器概览加入申请快捷入口。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
