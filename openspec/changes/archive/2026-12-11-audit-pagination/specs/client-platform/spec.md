# Spec Delta

## ADDED Requirements

### Requirement: 审计加载更多

客户端 SHALL 支持继续加载更早的审计日志。

#### Scenario: 按钮

- **WHEN** 还有更早日志
- **THEN** 审计页显示「加载更多」

#### Scenario: 追加

- **WHEN** 加载成功
- **THEN** 更早日志前插且不重复

#### Scenario: 末页

- **WHEN** 接口返回 `has_more=false`
- **THEN** 隐藏加载更多

#### Scenario: 清空

- **WHEN** 清空日志
- **THEN** 隐藏加载更多
