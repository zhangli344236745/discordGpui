# Proposal

## Why

设置里的「快捷键」页是较早写的 11 行列表，键盘和鼠标操作混在一起，也没有收录后来新增的
Alt+↑/↓ 提及定位、未读定位浮标等入口；用户很难从设置里发现这些能力。

## What Changes

- 快捷键页拆成「键盘」「鼠标与触控」两组。
- 补齐现有入口：快速切换器、提及上/下一条、Esc、未读定位、未读分隔线跳最新、
  标题栏 ⌘K 与 @N 等。
- 顶部说明补充 macOS ⌘ / Windows·Linux Ctrl 的差异，底部提示会随功能补充。
- 条目抽成常量并加单测，防止以后再漏。

**BREAKING**：无。纯客户端说明页。

## Capabilities

### New Capabilities

- `client-shortcuts`：客户端快捷键与鼠标操作说明页。

### Modified Capabilities

（无）

## Impact

- **代码**：`src/ui/settings/pages.rs`。
- **验证**：`cargo test` 新增快捷键清单断言；`client-e2e.sh` 不回归。
