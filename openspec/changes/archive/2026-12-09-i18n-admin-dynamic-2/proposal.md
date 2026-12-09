# Proposal

## Why

服务器设置仍有部分动态统计长句（角色对比、值班人、空档、命令调用、邀请增长、审计计数、成员筛选）在 English 下显示中文。

## What Changes

- 翻译权限模板对比：
  - 版本对比、新增/缺失角色。
- 值班与覆盖率：
  - 当前轮班/兜底、空档。
- 集成与用量：
  - Token/URL 只显示一次提示；
  - 命令调用次数、峰值、用户/频道筛选。
- 邀请增长：
  - 人数/次数、累计加入、去重用户、邀请上限。
- 审计与成员：
  - 全部 N 条、筛选条数、`N / M entries`、成员全部计数。
- 音效与自定义表情计数。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：服务器设置动态统计补充（第九批）。

## Impact

- **客户端**：`src/ui/server_settings/pages.rs`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（英文设置页）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
