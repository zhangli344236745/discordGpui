# Tasks

## 1. 状态

- [x] 1.1 `dnd_enabled/start/end` 替换单一枚举状态
- [x] 1.2 `dnd_active_at`、`shift_hour` 与边界单测
- [x] 1.3 预设快捷填充与匹配高亮

## 2. UI 与偏好

- [x] 2.1 开始/结束时间 ±1 小时行
- [x] 2.2 当前状态显示具体时段
- [x] 2.3 偏好新字段 + 旧 `dnd_schedule` 迁移

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-custom-dnd-hours --strict` 通过
