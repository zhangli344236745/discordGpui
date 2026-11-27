# Design

## Context

`osascript display notification` 没有点击回调；系统通知点击只能通过第三方封装（terminal-notifier）
或原生 UNUserNotificationCenter（需要 app bundle 与权限处理）。客户端是裸可执行文件，
terminal-notifier 已在本机可用，是最小改动路径。

## Goals / Non-Goals

**Goals：** 点击通知进入对应频道/私信；通知按会话合并；未安装工具时仍能提醒。

**Non-Goals：** 通知操作按钮、回复输入、原生 UNUserNotificationCenter、跨平台深链。

## Decisions

- **深链格式**：`channel:{id}` / `dm:{id}`。id 均为服务端 24 位数字串，作为 shell 参数安全。
- **跨进程传递**：辅助脚本把目标写入 `~/.config/discord-gpui/jump-request`（先写 `.tmp` 再 `mv`
  保证原子），客户端线程每 400ms 读取并删除，通过 async_channel 送到 UI。
- **窗口激活**：脚本末尾异步调用 `System Events` 把 `discord-gpui` 置前；即使用户在其它应用，
  跳转也能被看到。
- **应用时机**：在 `Render` 开头处理（此时有 `&mut Window`），可复用 `reset_session`、
  `ensure_channel_loaded`、`open_dm`；映射缺失时返回 false 留待下一帧。
- **通知合并**：`-group <target>` 让同一会话只保留最新一条通知。
- **回退**：找不到 terminal-notifier 时使用 osascript；通知仍显示，只是无点击动作。
- **安全**：脚本参数只接受客户端生成的目标；正文由 terminal-notifier 参数传递，不进入 shell。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 首次通知需要系统授权 terminal-notifier | 运维文档说明一次性允许；拒绝后可在系统设置开启 |
| 轮询线程常驻 | 400ms 一次 stat/read，开销可忽略；进程退出即结束 |
| 通知点击与会话同步竞争 | 映射缺失时保留目标重试，最多持续到会话出现 |
| 脚本路径含空格 | `-execute` 中给脚本与目录加双引号 |
