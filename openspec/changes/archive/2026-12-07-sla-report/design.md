# Design

## 采样

- `service_checks(component,status,checked_at)`；
- 每 `HEALTH_SAMPLE_SECONDS`（默认 300）采样；
- 保留 `HEALTH_RETENTION_DAYS`（默认 90）天；
- 后台任务启动/停止随应用。

## 计算

- 可用率 = operational 检查数 / 总检查数；
- 降级次数 = operational → 非 operational 的转移次数；
- 每日按 UTC 日期聚合；
- 无采样显示「暂无采样」，不影响状态页。

## 客户端

支持页显示 7/30/90 天、组件可用率、降级次数与每日条形。

## 取舍

- 采样精度 5 分钟，不捕获瞬时抖动；
- 不做外部探针；
- SLA 仅展示，不生成合同承诺。
