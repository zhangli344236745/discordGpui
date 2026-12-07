# Spec Delta

## ADDED Requirements

### Requirement: 发现页个性化推荐

发现页 SHALL 根据用户已加入服务器推荐未加入的公开服务器。

#### Scenario: 分类兴趣

- **WHEN** 用户加入了「游戏」分类服务器
- **THEN** 其他「游戏」服务器获得更高排序与对应理由

#### Scenario: 标签相似

- **WHEN** 候选与已加入服务器共享标签
- **THEN** 候选获得加分

#### Scenario: 排除已加入

- **WHEN** 服务器已在用户服务器列表
- **THEN** 不出现在推荐中

#### Scenario: 无人兴趣

- **WHEN** 用户没有已加入服务器
- **THEN** 按成员规模返回热门社区

#### Scenario: 数量限制

- **WHEN** 请求 `limit`
- **THEN** 最多返回该数量，范围 1–20

#### Scenario: 客户端加入

- **WHEN** 点击推荐卡片加入
- **THEN** 加入服务器并刷新推荐与目录
