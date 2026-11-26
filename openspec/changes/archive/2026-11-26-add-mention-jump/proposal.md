# Proposal

## Why

频道里出现 `@你` / `@everyone` 时，用户只能手动往上翻或依赖全局搜索；长频道里连续找下一条
提及很费劲。标题栏也没有任何「本频道有几条提及」的提示。

## What Changes

- 标题栏新增「@N」提及入口，仅当当前会话存在 `@我` / `@everyone` / `@here` 时显示。
- 点击入口或按 Alt+↓ / Alt+↑，按顺序循环跳转到下一条 / 上一条提及，滚动并高亮。
- 跳转后在顶部提示「提及 2/5 · 作者」，跨会话切换时重置循环位置。
- 匹配用户名与显示名（不区分大小写），并排除 `@demolition` 这类更长用户名误命中。

**BREAKING**：无。纯客户端导航，不新增后端接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充「会话内提及导航」要求。

## Impact

- **代码**：`src/app.rs`（提及扫描、循环定位、快捷键）、`src/ui/chat/header.rs`（入口与角标）、
  `README.md`。
- **验证**：`cargo test` 覆盖提及识别；`client-e2e.sh` 不回归。
