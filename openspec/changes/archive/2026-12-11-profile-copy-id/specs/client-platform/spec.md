# Spec Delta

## ADDED Requirements

### Requirement: 资料卡复制用户 ID

客户端 SHALL 允许从资料卡复制用户 ID。

#### Scenario: 有 ID

- **WHEN** 打开可解析 ID 的资料卡
- **THEN** 显示「复制 ID」

#### Scenario: 复制

- **WHEN** 点击复制
- **THEN** 用户 ID 写入剪贴板

#### Scenario: 无 ID

- **WHEN** 无法解析用户 ID
- **THEN** 不显示复制入口

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 显示 `Copy ID`
