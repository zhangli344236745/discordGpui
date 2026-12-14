# Spec Delta

## ADDED Requirements

### Requirement: 收藏频道同步

服务端 SHALL 在收藏变化后通知用户各端。

#### Scenario: 收藏

- **WHEN** 新增收藏
- **THEN** 推送 `CHANNEL_FAVORITES_UPDATE`

#### Scenario: 取消

- **WHEN** 删除收藏
- **THEN** 推送 `CHANNEL_FAVORITES_UPDATE`

#### Scenario: 幂等

- **WHEN** 重复收藏或取消不存在的收藏
- **THEN** 返回 204 且不重复推送

#### Scenario: 权限

- **WHEN** 收藏非成员服务器的频道或私信频道
- **THEN** 返回 404
