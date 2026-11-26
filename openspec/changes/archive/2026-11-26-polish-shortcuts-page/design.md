# Design

## Context

快捷键处理集中在 `DiscordApp::handle_shortcut`（⌘K、Esc、Alt+方向键）与输入框（Enter /
Shift+Enter）；鼠标入口分散在标题栏、消息工具栏与浮标。设置页需要一份可维护的映射。

## Goals / Non-Goals

**Goals：** 一页看全键盘和鼠标入口；新增功能时容易补充。

**Non-Goals：** 自定义/改键、导入导出配置、从后端 `/users/@me/shortcuts` 动态覆盖。

## Decisions

- 两组静态表：`KEYBOARD_SHORTCUTS` 与 `POINTER_ACTIONS`，渲染共用 `shortcut_row`。
- 键位列固定宽度、说明列 `flex_1 + min_w_0`，长说明不挤压按键标签。
- 单测只校验关键条目存在，避免文案微调导致脆弱断言。
- 页脚注明「快捷键与鼠标操作会随新功能持续补充」。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 文案与实际行为漂移 | 关键条目有单测，新增入口时同步更新常量 |
| 平台差异 | 顶部说明 macOS ⌘ / Windows·Linux Ctrl |
