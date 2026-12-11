# Spec Delta

## ADDED Requirements

### Requirement: 通话记录时间筛选

客户端 SHALL 支持按时间范围筛选通话记录。

#### Scenario: 今天

- **WHEN** 选择「今天」
- **THEN** 只显示近 24 小时记录

#### Scenario: 7/30 天

- **WHEN** 选择对应档位
- **THEN** 使用对应秒阈值过滤

#### Scenario: 全部

- **WHEN** 选择「全部」
- **THEN** 显示所有本地记录

#### Scenario: 导出

- **WHEN** 应用时间范围后导出
- **THEN** CSV 只包含匹配记录

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 筛选标签显示英文
