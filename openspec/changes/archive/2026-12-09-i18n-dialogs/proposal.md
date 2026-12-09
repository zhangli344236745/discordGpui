# Proposal

## Why

主要页面已英文化，但大量弹窗、面板、频道/服务器设置、快捷切换器、活动与提醒界面仍显示中文。

## What Changes

- 覆盖所有 UI 目录中直接 `.child("中文")` 的静态文案（约 190 条唯一字符串）。
- 新增约 170 条字典：
  - 创建服务器/频道/活动/投票/分组；
  - 好友、消息请求、搜索中心、快捷切换器；
  - 频道与服务器设置、权限覆盖、角色；
  - 提醒、定时消息、转发、附件、屏幕选择、语音历史等。
- 静态直接文案统一走 `i18n::t()`；动态 format 仍按需分支。
- 未收录字符串继续回退中文。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：弹窗与面板英文化（第六批）。

## Impact

- **客户端**：`src/i18n.rs` 与 `src/ui/**/*.rs`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（英文界面）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
