# Proposal

## Why

收件箱只能整条已读/清除；如果某个频道或私信持续产生噪音，用户只能把通知一条条清掉，或者去
改频道通知级别（私信没有这个入口）。需要按来源静音。

## What Changes

- 每条通知增加「静音」操作：把该通知所属来源（频道 / 私信 / 好友请求）加入本地静音列表。
- 静音后该来源的当前与未来通知都不再出现在收件箱，头部未读数与筛选计数同步减少。
- 收件箱显示「已静音」行，列出被静音的来源并支持逐个取消；再次打开/重启仍保持。
- 静音列表按账号保存到 `notification-mutes-<用户 id>.json`，0600 权限。
- 不修改服务端频道通知级别，避免影响系统级角标/声音设置。

**BREAKING**：无。纯客户端展示层过滤。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充「收件箱按来源静音」要求。

## Impact

- **代码**：`src/app.rs`（静音状态/持久化/过滤）、`src/ui/chat/inbox_panel.rs`、`README.md`。
- **验证**：`cargo test` 新增静音文件往返单测；`client-e2e.sh` 不回归。
