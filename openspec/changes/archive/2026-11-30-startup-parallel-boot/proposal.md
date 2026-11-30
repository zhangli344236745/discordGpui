# Proposal

## Why

首屏同步依次请求账号、服务器列表、通知与书签，四个互不依赖的请求串行等待，增加启动首屏时间。

## What Changes

- `fetch_boot` 使用并发 join 同时请求 `/users/@me`、`/servers`、`/notifications`、`/bookmarks`。
- 任一必需请求失败仍返回错误，行为与串行版本一致。
- `futures-util` 改为常驻依赖，供默认构建使用。

**BREAKING**：无。仅请求调度变化。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-session-boot`：首屏独立请求并发。

## Impact

- **客户端**：`app.rs`、`Cargo.toml`。
- **验证**：cargo test、client-e2e。
