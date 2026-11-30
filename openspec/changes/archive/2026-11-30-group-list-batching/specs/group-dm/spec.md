# Spec Delta

## ADDED Requirements

### Requirement: 群组列表批量汇总

群组列表接口 MUST 批量加载成员、未读与最后消息，查询次数不得随群数量线性增长。

#### Scenario: 拉取群列表

- **WHEN** 用户请求群组列表
- **THEN** 服务端以常数级查询返回每个群的成员、未读与最后消息

#### Scenario: 未读准确性

- **WHEN** 各群存在不同已读游标与新消息
- **THEN** 每个群的未读数与单群详情一致

#### Scenario: 最后消息

- **WHEN** 群内有文本、贴纸或空正文消息
- **THEN** 返回与单群实现相同的文案与时间

#### Scenario: 查询回归

- **WHEN** 测试拉取 6 个群的列表
- **THEN** SELECT 语句数量保持在阈值内
