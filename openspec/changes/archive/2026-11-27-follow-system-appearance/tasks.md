# Tasks

## 1. 客户端

- [x] 1.1 订阅 `observe_window_appearance` 并保存句柄
- [x] 1.2 仅「跟随系统」时重新应用色板与组件主题
- [x] 1.3 复用 `set_theme(System, ...)` 保持单一逻辑

## 2. 验证与归档

- [x] 2.1 `cargo test`（78 passed）
- [x] 2.2 `client-e2e` 通过
- [x] 2.3 `openspec validate follow-system-appearance --strict`
- [ ] 2.4 真机切换 macOS 外观（浅色 ↔ 深色）做最终视觉确认（自动化环境无法触发系统外观事件）
