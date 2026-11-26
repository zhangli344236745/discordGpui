# Design

## Context

浏览位置现在存在 `DiscordApp::scroll_memory`，只在本次进程有效。客户端已有每个账号独立的
session 文件路径（`NetConfig.session_file`），适合作为同目录状态文件的位置来源。

## Goals / Non-Goals

**Goals：** 跨重启恢复；账号隔离；文件权限 0600；写入失败不影响聊天。

**Non-Goals：** 云端同步、跨设备一致、保存像素级偏移。

## Decisions

- 路径：`session_file.with_file_name("scroll-memory-<me_id>.json")`；`me_id` 为空时用
  `anonymous`，并把 `/`、`\` 替换为 `_`。
- 文件内容：`HashMap<会话键, 消息 id>` 的 JSON。
- 启动：`apply_hydrated_inner` 在 `!keep_view` 时先 `load_scroll_memory()`，再
  `position_after_open()`，保证第一次定位就能用上。
- 变更：`remember_scroll_position`、滚到底清除、`jump_to_latest` 后写回；错误全部 `let _ =`。
- 退出登录只清内存，不删文件；下次登录仍能恢复。
- 写文件时创建父目录，Unix 下 `chmod 0600`。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 消息 id 失效 | 恢复时找不到就回到底部 |
| 文件损坏 | 反序列化失败视为空记忆，不阻塞启动 |
| 跨账号串位 | 文件名带用户 id，路径按账号独立 |
