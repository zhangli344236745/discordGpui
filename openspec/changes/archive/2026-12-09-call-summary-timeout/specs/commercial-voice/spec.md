# Spec Delta

## ADDED Requirements

### Requirement: 响铃超时摘要

系统 SHALL 在私信通话响铃超时后写入一条未接听摘要。

#### Scenario: 超时结束

- **WHEN** 呼叫超过响铃时限仍未接听
- **THEN** 通话置为 timeout 并写入 call 摘要

#### Scenario: 摘要内容

- **WHEN** 客户端加载超时摘要
- **THEN** 卡片显示「未接听」，包含双方参与者

#### Scenario: 幂等

- **WHEN** 超时任务重复扫描同一条呼叫
- **THEN** 只写一条摘要

#### Scenario: 事件顺序

- **WHEN** 超时发生
- **THEN** 仍推送 CALL_END，且摘要消息随后可拉取
