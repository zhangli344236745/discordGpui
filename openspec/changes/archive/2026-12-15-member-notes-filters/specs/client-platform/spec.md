# Spec Delta

## ADDED Requirements

### Requirement: 审核备注筛选

客户端 SHALL 提供作者与时间筛选。

#### Scenario: 作者

- **WHEN** 选择某作者或全部作者
- **THEN** 重新拉取对应结果

#### Scenario: 时间

- **WHEN** 选择 24 小时/7 天/30 天/全部时间
- **THEN** 重新拉取对应结果

#### Scenario: 搜索叠加

- **WHEN** 已选筛选并输入搜索词
- **THEN** 在结果上继续本地过滤

#### Scenario: 空结果

- **WHEN** 有筛选或搜索但无结果
- **THEN** 显示「没有匹配的备注」而非「暂无审核备注」
