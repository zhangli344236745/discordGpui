# Spec Delta

## ADDED Requirements

### Requirement: 状态清除时长

客户端 SHALL 允许选择自定义状态自动清除时长。

#### Scenario: 选择

- **WHEN** 点击 30 分钟/1 小时/4 小时/24 小时/7 天/永不
- **THEN** 高亮所选并随保存提交

#### Scenario: 保留

- **WHEN** 未选择时长就保存
- **THEN** 保留当前过期时间

#### Scenario: 提示

- **WHEN** 当前状态有自动清除
- **THEN** 显示提示

#### Scenario: 到期

- **WHEN** 收到 `CUSTOM_STATUS_CLEARED`
- **THEN** 清空本人状态与过期标记

#### Scenario: 旧数据

- **WHEN** 旧快照/响应没有过期字段
- **THEN** 视为永久状态
