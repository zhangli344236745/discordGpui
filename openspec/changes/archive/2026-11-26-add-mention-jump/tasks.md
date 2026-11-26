# Tasks

## 1. 识别与定位

- [x] 1.1 `mention_positions` 纯函数（用户名/显示名/ everyone / here，带边界）
- [x] 1.2 `mention_cursor` 状态与 `jump_mention(direction)` 循环定位
- [x] 1.3 切会话时重置游标

## 2. 入口

- [x] 2.1 标题栏「@N」入口（有提及时显示）
- [x] 2.2 Alt+↓ / Alt+↑ 快捷键
- [x] 2.3 顶部提示「提及 x/y · 作者」

## 3. 验证

- [x] 3.1 `cargo test` 通过（新增提及识别单测）
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-mention-jump --strict` 通过
