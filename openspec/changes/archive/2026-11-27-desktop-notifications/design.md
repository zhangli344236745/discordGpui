# Design

## Context

`should_play_message_sound` 同时承担「是否提醒」与「是否播放音效」两件事；通知条件（免打扰、
当前会话、频道级别）可以复用，但系统通知不应依赖音效开关。消息到达入口有频道 `insert_message`
与私信 `insert_dm_message`。

## Goals / Non-Goals

**Goals：** 后台也能看到提及/私信提醒；开关可控；不打扰当前会话与免打扰时段。

**Non-Goals：** Windows/Linux 原生通知、通知点击跳转、APNs、通知分组/操作按钮。

## Decisions

- **拆条件**：抽出 `should_alert`（免打扰 + 当前会话 + 频道级别），音效与系统通知各自叠加开关；
  避免「关掉提示音就连系统通知也没了」。
- **发送方式**：macOS 用 `osascript display notification`，无需额外依赖；字符串转义 `\` 与 `"`，
  正文截断 120 字。进程 spawn 后不等待，失败静默（macOS 可能未授权通知）。
- **开关**：新增 `desktop_notifications`，默认 `true`；与 `notifications_on`（桌面通知总开关）
  同时为真才发送；免打扰期间不发。
- **摘要**：正文为空时按 `msg_type` 映射占位，避免空通知。
- **私信缓冲**：`insert_dm_message` 找不到 `dm_id → friend` 时把 DTO 放入 `pending_dm_messages`
  （上限 50），`apply_hydrated_inner` 末尾刷新映射后统一补入；解决「新会话首条消息丢失」。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 用户未授权通知 | 失败静默，不阻塞消息；运维文档说明系统设置里允许 |
| 通知过多 | 当前会话/免打扰/频道级别过滤；私信只对非当前会话提醒 |
| 脚本注入 | 转义引号与反斜杠，正文为用户消息但只作为 AppleScript 字符串 |
| 缓冲堆积 | 上限 50 条，刷新后清空 |
