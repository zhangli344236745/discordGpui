# Spec Delta

## ADDED Requirements

### Requirement: 资料卡共同关系

客户端 SHALL 在资料卡展示与对方的共同服务器、共同好友与共同私信。

#### Scenario: 打开资料卡

- **WHEN** 打开他人资料卡
- **THEN** 拉取并展示共同关系

#### Scenario: 本人

- **WHEN** 打开自己的资料卡
- **THEN** 不请求也不展示共同关系

#### Scenario: 名称映射

- **WHEN** 共同服务器/好友有本地名称
- **THEN** 展示名称而非 ID

#### Scenario: 关闭

- **WHEN** 关闭或切换资料卡
- **THEN** 清空旧的共同关系

#### Scenario: 离线

- **WHEN** 离线打开资料卡
- **THEN** 不请求，保持资料卡其它内容
