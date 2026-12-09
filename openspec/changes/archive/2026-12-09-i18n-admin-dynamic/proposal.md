# Proposal

## Why

主要界面已英文化，但设置页与服务器设置页仍有动态统计长句（成员数、安装数、消息数、值班班次、Webhook/Bot 活动、审核意见、权限、覆盖率、趋势）会回退中文。

## What Changes

- 翻译设置页动态统计：
  - 应用审核：权限数、评分、安装数、client_secret、审核意见；
  - 数据页：消息/频道数、快照条目数、滚动位置数；
  - 免打扰时段、周几标签、SLA 分钟。
- 翻译服务器设置动态统计：
  - 值班窗口/班次、覆盖率；
  - Bot 已发消息与最近活动；
  - Webhook 投递次数与最近投递；
  - 权限、频道、等级、邀请、成员总数、举报原因；
  - 近 7/30 天趋势与分析。
- 动态模板统一 `is_en()` 分支，保留数字与时间格式。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：管理页动态统计英文化（第八批）。

## Impact

- **客户端**：`src/ui/settings/pages.rs`、`src/ui/server_settings/pages.rs`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（英文设置页）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
