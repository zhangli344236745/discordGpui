# Spec Delta

## ADDED Requirements

### Requirement: 发现页收藏

客户端 SHALL 允许收藏发现页服务器。

#### Scenario: 收藏

- **WHEN** 点击卡片星标
- **THEN** 服务器加入收藏并显示填充星标

#### Scenario: 取消

- **WHEN** 再次点击星标
- **THEN** 从收藏移除

#### Scenario: 筛选

- **WHEN** 启用「收藏」筛选
- **THEN** 只显示收藏服务器

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 恢复收藏列表
