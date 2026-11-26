# Proposal

## Why

上一轮的会话浏览位置只存在内存里，重启客户端后就丢失，长频道仍要重新翻。需要把位置按账号
持久化，同时保持 0600 权限与账号隔离。

## What Changes

- 浏览位置写入与 session 文件同目录的 `scroll-memory-<用户 id>.json`。
- 启动水合完成后加载该文件，再执行打开会话的定位逻辑，因此重启后也能恢复。
- 切换会话、滚到底、跳最新时更新文件；文件读写失败静默降级，不影响正常使用。
- 文件创建目录并设置 0600；不同账号使用不同文件。

**BREAKING**：无。纯客户端本地状态，不改变后端。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-client-resilience`：扩展「会话浏览位置恢复」为跨重启持久化，并补充账号隔离与文件权限。

## Impact

- **代码**：`src/app.rs`（读写文件、启动加载、变更时保存）、`src/net/worker.rs`（暴露 session 路径）、
  `README.md`。
- **验证**：`cargo test` 新增文件往返单测；`client-e2e.sh` 不回归。
