# Design

## Context

`ThemeChoice` 有 Light / Dark / System 三档；`set_theme` 同时切换自定义色板与 gpui-component 主题。
GPUI 的 `Window::observe_window_appearance` 会在 macOS 系统外观变化时回调
`(&mut Window, &mut App)`，但回调需要长期持有订阅句柄。

## Goals / Non-Goals

**Goals：** 运行中切换系统深浅色时，选择「跟随系统」的窗口立即更新。

**Non-Goals：** 跟随系统强调色/透明度、按显示器独立主题、主题动画过渡。

## Decisions

- 在 `DiscordApp::new` 构造完成后创建订阅，保存到 `appearance_sub: Option<Subscription>`；
  订阅随实体一起存活，避免句柄被立即 drop 导致失效。
- 回调内先判断 `theme_choice == System`，再复用 `set_theme(System, window, cx)`，
  与手动切换走同一路径（色板 + 组件主题 + notify），避免两套逻辑分叉。
- 显式 Light/Dark 时不响应系统变化，尊重用户选择。
- 启动仍通过 `pending_theme` + `window.appearance()` 应用，覆盖「启动时就是浅色/深色」的场景。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 回调在非主线程 | GPUI 保证窗口回调在主线程，`WeakEntity::update` 安全 |
| 订阅被提前释放 | 句柄存入实体字段，生命周期与窗口一致 |
| 重复设置主题 | `set_theme` 幂等，仅重建颜色，不写盘 |
