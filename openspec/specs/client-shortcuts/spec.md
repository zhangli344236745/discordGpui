# client-shortcuts Specification

## Purpose

定义客户端快捷键与鼠标入口的说明页：把实际生效的全局快捷键、标题栏入口和常用操作按键盘 / 鼠标分组呈现，避免功能更新后说明过时。

## Requirements

### Requirement: 快捷键与操作说明

客户端 SHALL 在用户设置中提供快捷键说明页，覆盖当前实际生效的键盘快捷键与常用鼠标入口，并按键盘 / 鼠标分组展示；全局键盘 MUST 提供设置与帮助中心入口。

#### Scenario: 查看键盘快捷键

- **WHEN** 用户打开设置 → 快捷键
- **THEN** 「键盘」组列出 Enter、Shift+Enter、Ctrl/⌘+K、Ctrl/⌘+,、Ctrl/⌘+/、↑/↓、Alt+↓/Alt+↑、Esc 及说明

#### Scenario: 打开设置

- **WHEN** 用户按 Ctrl/⌘ + ,
- **THEN** 打开用户设置；再次按下关闭

#### Scenario: 打开帮助中心

- **WHEN** 用户按 Ctrl/⌘ + /
- **THEN** 打开帮助中心

#### Scenario: 查看鼠标入口

- **WHEN** 用户查看同一页面
- **THEN** 「鼠标与触控」组列出资料卡、设置、⌘K、@N、消息菜单、未读定位、跳到最新、GIF、帮助中心等入口

#### Scenario: 平台差异

- **WHEN** 用户在 macOS 或 Windows / Linux 上阅读页面
- **THEN** 页面明确说明 ⌘ 与 Ctrl 的对应关系

#### Scenario: 新功能补充

- **WHEN** 客户端新增全局快捷键或标题栏入口
- **THEN** 说明页同步补充对应条目，并可被单测发现遗漏
