# Tasks

## 1. 状态与判定

- [x] 1.1 `DndSchedule` 预设、key、跨午夜判定
- [x] 1.2 `local_hour()`（libc）
- [x] 1.3 边界单测

## 2. 接线

- [x] 2.1 消息提示音检查免打扰
- [x] 2.2 设置页时段 chips 与当前状态
- [x] 2.3 偏好字段、导出/导入/自动保存

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-dnd-schedule --strict` 通过
