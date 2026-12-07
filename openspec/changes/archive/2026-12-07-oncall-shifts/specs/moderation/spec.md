# Spec Delta

## ADDED Requirements

### Requirement: 值班轮班表

服务器 SHALL 能按时间区间安排值班轮班。

#### Scenario: 当前轮班优先

- **WHEN** 当前时间命中某个轮班
- **THEN** 值班联系人返回该轮班成员，来源为 `shift`

#### Scenario: 无轮班回落

- **WHEN** 当前没有命中轮班且设置了兜底值班人
- **THEN** 返回兜底值班人，来源为 `fallback`

#### Scenario: 时间重叠

- **WHEN** 新增轮班与已有轮班区间重叠
- **THEN** 返回 400

#### Scenario: 非法区间

- **WHEN** 结束时间不晚于开始时间或超过 30 天
- **THEN** 返回 400

#### Scenario: 非成员

- **WHEN** 轮班负责人不是服务器成员
- **THEN** 返回 400

#### Scenario: 举报通知

- **WHEN** 产生新举报且当前有轮班
- **THEN** 轮班成员收到 `report_oncall` 通知

#### Scenario: 删除轮班

- **WHEN** 管理员删除当前轮班
- **THEN** 后续举报回落到兜底值班人或普通审核成员
