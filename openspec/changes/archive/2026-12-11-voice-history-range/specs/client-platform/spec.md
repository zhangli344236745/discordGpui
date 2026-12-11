# Spec Delta

## ADDED Requirements

### Requirement: 语音记录时间筛选

客户端 SHALL 支持按时间范围筛选语音记录。

#### Scenario: 今天

- **WHEN** 选择「今天」
- **THEN** 只显示近 24 小时加入记录

#### Scenario: 7/30 天

- **WHEN** 选择对应档位
- **THEN** 使用对应秒阈值

#### Scenario: 进行中

- **WHEN** 当前仍在语音频道
- **THEN** 进行中记录始终显示

#### Scenario: 导出

- **WHEN** 应用时间范围后导出
- **THEN** CSV 只包含匹配历史
