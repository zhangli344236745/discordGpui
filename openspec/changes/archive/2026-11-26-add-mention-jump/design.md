# Design

## Context

消息已带 id 与正文，`reveal_message(index)` 能滚动并高亮；快捷键入口集中在
`DiscordApp::handle_shortcut`。缺的是「找出当前会话中的提及」与循环游标。

## Goals / Non-Goals

**Goals：** 一眼看到本会话提及数；键盘连续跳到上/下一条提及。

**Non-Goals：** 跨频道提及列表、已读提及状态、按角色/用户过滤。

## Decisions

- 纯函数 `mention_positions(texts, username, display_name)`：
  - 命中 `@用户名`、`@显示名`（不区分大小写）、`@everyone`、`@here`；
  - 用户名后必须是 ASCII 字母数字/下划线/连字符之外的字符，避免 `@demolition` 误命中
    `@demo`，但允许 `@demo你好`。
- `mention_cursor: Option<usize>` 保存上次跳到的消息下标；切换会话时清空。
- `jump_mention(direction)`：把游标映射回提及列表位置，前后循环；首次向下取第一条，
  首次向上取最后一条；随后 `reveal_message` 滚动高亮，并用顶部提示条显示序号与作者。
- 快捷键放在 `handle_shortcut`：`Alt+↓` / `Alt+↑`，快速切换器打开时不响应。
- 标题栏入口用 `@N` 胶囊，点击等价于 Alt+↓。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 输入框可能吞掉 Alt+方向键 | 根节点 `on_key_down` 冒泡处理；同时保留可见的标题栏按钮 |
| 加载更早消息后下标变化 | 游标找不到时视为首次跳转，从列表头/尾重新开始 |
| 误命中相似用户名 | 使用后缀边界判断 |
