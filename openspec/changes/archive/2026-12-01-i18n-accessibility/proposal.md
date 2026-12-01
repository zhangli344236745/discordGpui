# Proposal

## Why

语言设置是静态假选项，选择英文不会生效；关键操作也缺少键盘入口，商业产品的可访问性与国际化基础不足。

## What Changes

- 新增 `Language` 枚举（`zh-CN` / `en-US`），选择持久化到偏好文件。
- 登录页与用户设置导航/标题接入中英文案；英文内容仍在逐步覆盖，并在语言页明确说明。
- 新增全局快捷键：`Ctrl/⌘ + ,` 打开/关闭用户设置，`Ctrl/⌘ + /` 打开帮助中心。
- 快捷键说明页同步补充两个入口。
- 语言解析与核心文案增加单元测试。

**BREAKING**：无。默认仍为简体中文。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-appearance`：界面语言偏好。
- `client-shortcuts`：设置与帮助中心键盘入口。

## Impact

- **客户端**：新增 `i18n.rs`、偏好字段、登录页、设置侧栏/语言页、全局快捷键。
- **验证**：cargo test、build-voice、client-e2e。
