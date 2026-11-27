# Proposal

## Why

客户端有应用内通知中心、提示音和 WebPush，但没有桌面系统通知：窗口在后台时用户看不到新私信/提及。
审计中「桌面客户端暂无系统通知/APNs」一直未闭环。

## What Changes

- 新增「系统通知」开关（默认开），与「桌面通知」「免打扰」共同生效，随偏好文件持久化/导入导出。
- 收到消息且满足提醒条件时调用 macOS 通知中心：
  - 频道：标题「服务器 · 频道」，正文为消息摘要；
  - 私信：标题「@好友」；
  - 空正文按类型显示 `[贴纸]` / `[GIF]` / `[附件]` / `[投票]` / `[转发消息]`。
- 通知走 `osascript display notification`，转义引号/反斜杠并限制 120 字；非 macOS 为空实现。
- 修复私信消息早于 `DM_CREATE` 到达时被丢弃：未知 `dm_id` 的消息先缓冲，结构刷新后补入。

**BREAKING**：无。偏好新增可选字段；旧偏好缺省即开启。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：macOS 系统通知。
- `direct-messaging`：未知会话消息缓冲。

## Impact

- **客户端**：`src/app.rs`、`src/data/persist.rs`、`src/ui/settings/pages.rs`。
- **文档**：`docs/functional-gaps.md`、`docs/operations.md`（通知权限说明）。
- **验证**：`cargo test`、`client-e2e`、真机私信触发通知横幅。
