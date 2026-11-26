# Proposal

## Why

浏览位置现在会写入本地文件，但设置里看不到文件在哪、存了多少会话，也没有清理入口；用户想重置
阅读位置只能手动删文件。

## What Changes

- 「数据与存储」新增「浏览位置」分组：
  - 显示浏览位置文件路径（离线模式显示「仅在线模式保存」）
  - 显示已记忆会话数量
  - 「清除浏览位置」按钮：清空内存并删除磁盘文件
- 操作后在「最近一次操作」显示结果，右侧「回到最新」浮标随记忆清除而消失。
- 说明文字明确只保存消息 id，不包含正文。

**BREAKING**：无。纯客户端设置页。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-client-resilience`：补充浏览位置数据的可见与清理要求。

## Impact

- **代码**：`src/app.rs`（路径/数量/清除方法）、`src/ui/settings/pages.rs`、`README.md`。
- **验证**：`cargo test`、`client-e2e.sh`。
