# Tasks

## 1. 状态

- [x] 1.1 `dnd_days` 位掩码与默认每天
- [x] 1.2 `local_weekday()` / `dnd_active_on`
- [x] 1.3 日期摘要与单测

## 2. UI 与偏好

- [x] 2.1 生效日期 7 个 chips
- [x] 2.2 状态显示日期摘要
- [x] 2.3 偏好 `dnd_days` 导出/导入/自动保存

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-dnd-weekdays --strict` 通过
