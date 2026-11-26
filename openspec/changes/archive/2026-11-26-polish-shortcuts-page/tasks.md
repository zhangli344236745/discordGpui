# Tasks

## 1. 页面

- [x] 1.1 键盘 / 鼠标与触控分组
- [x] 1.2 补齐 ⌘K、Alt+↑/↓、未读定位、@N、分隔线跳最新等条目
- [x] 1.3 平台说明与页脚提示

## 2. 可维护性

- [x] 2.1 条目抽成常量，共用 `shortcut_row`
- [x] 2.2 单测断言关键快捷键与操作存在

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate polish-shortcuts-page --strict` 通过
