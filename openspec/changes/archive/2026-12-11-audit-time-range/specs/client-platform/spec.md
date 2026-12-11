# Spec Delta

## ADDED Requirements

### Requirement: 审计时间范围筛选

客户端 SHALL 支持按时间范围筛选审计日志。

#### Scenario: 24 小时

- **WHEN** 选择「24 小时」
- **THEN** 只显示近 24 小时日志

#### Scenario: 7/30 天

- **WHEN** 选择对应档位
- **THEN** 使用对应分钟阈值过滤

#### Scenario: 组合筛选

- **WHEN** 已选择类别或输入关键词
- **THEN** 时间范围在其基础上继续过滤

#### Scenario: 导出

- **WHEN** 应用时间范围后导出
- **THEN** CSV 只包含匹配日志
