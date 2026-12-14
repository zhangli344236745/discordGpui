# Spec Delta

## ADDED Requirements

### Requirement: 收藏同步客户端

客户端 SHALL 在线同步发现页收藏并保留离线回退。

#### Scenario: 打开发现页

- **WHEN** 在线进入发现页
- **THEN** 拉取服务端收藏并更新本地

#### Scenario: 切换

- **WHEN** 点击星标
- **THEN** 本地立即更新并异步同步服务端

#### Scenario: 失败

- **WHEN** 同步失败
- **THEN** 回滚本地状态并提示

#### Scenario: 离线

- **WHEN** 离线
- **THEN** 仅更新本地快照
