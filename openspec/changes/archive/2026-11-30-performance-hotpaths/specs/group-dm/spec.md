# Spec Delta

## ADDED Requirements

### Requirement: 群消息历史批量序列化

群消息历史接口 MUST 批量加载作者、附件与回应，单页查询次数不得随消息条数线性增长。

#### Scenario: 拉取一页历史

- **WHEN** 成员请求 50 条群消息历史
- **THEN** 服务端以常数级查询完成作者、附件与回应组装

#### Scenario: 回应与附件完整

- **WHEN** 历史消息包含附件或多个回应
- **THEN** 返回结构与非批量实现一致，`me` 标记仍按查看者计算

#### Scenario: 查询回归

- **WHEN** 测试拉取 20 条群消息历史
- **THEN** SELECT 语句数量保持在阈值内，防止退回逐条查询
