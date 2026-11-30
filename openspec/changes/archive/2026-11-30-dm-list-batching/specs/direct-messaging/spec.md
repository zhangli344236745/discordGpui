# Spec Delta

## ADDED Requirements

### Requirement: 私信会话列表批量汇总

私信列表接口 MUST 批量加载伙伴、最后消息、草稿与未读，查询次数不得随会话数线性增长。

#### Scenario: 拉取私信列表

- **WHEN** 用户请求私信会话列表
- **THEN** 服务端以常数级查询返回每个会话的伙伴、预览、未读与置顶状态

#### Scenario: 未读准确性

- **WHEN** 不同会话有不同已读游标与新消息
- **THEN** 每个会话未读数与单会话摘要一致

#### Scenario: 草稿标记

- **WHEN** 某会话存在草稿
- **THEN** 列表项 `has_draft` 为 true

#### Scenario: 查询回归

- **WHEN** 测试拉取 6 个会话
- **THEN** SELECT 语句数量保持在阈值内
