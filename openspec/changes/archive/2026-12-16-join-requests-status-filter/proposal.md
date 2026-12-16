# Proposal

## Why

加入申请页只展示待处理记录；管理员无法回看已通过/已拒绝申请，也看不到拒绝理由。

## What Changes

- 加入申请页新增状态筛选：待处理 / 已通过 / 已拒绝。
- 切换状态重新拉取对应分页列表；待处理角标不受其它状态影响。
- 非待处理记录显示通过/拒绝状态；已拒绝记录显示拒绝理由。
- 「全部通过」仅在待处理状态且已加载全部时显示。
- 服务端补充状态分页与拒绝理由测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：加入申请状态筛选与历史查看。

## Impact

- **客户端**：`net/dto.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：仅补测试（分页接口已支持 `status`）。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
