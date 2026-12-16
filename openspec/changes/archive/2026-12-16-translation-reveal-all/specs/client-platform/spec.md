# Spec Delta

## ADDED Requirements

### Requirement: 批量展开收起原文

客户端 SHALL 支持批量展开或收起已加载译文消息的原文。

#### Scenario: 全部展开

- **WHEN** 点击「全部展开原文」
- **THEN** 已加载的译文消息全部显示原文

#### Scenario: 全部收起

- **WHEN** 点击「全部收起原文」
- **THEN** 所有已展开原文重新隐藏

#### Scenario: 新消息

- **WHEN** 全部展开后收到新译文消息
- **THEN** 新消息仍默认隐藏原文

#### Scenario: 范围

- **WHEN** 执行批量操作
- **THEN** 覆盖当前已加载的频道、私信与群组消息
