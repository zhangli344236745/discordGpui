# Spec Delta

## ADDED Requirements

### Requirement: 加入前服务器详情预览

发现页 SHALL 在加入前展示服务器详情。

#### Scenario: 预览已上架服务器

- **WHEN** 请求已通过审核的公开服务器详情
- **THEN** 返回所有者、成员数、分类频道与欢迎规则

#### Scenario: 未上架服务器

- **WHEN** 请求未审核或未公开服务器
- **THEN** 返回 404

#### Scenario: 加入状态

- **WHEN** 用户已是成员
- **THEN** 详情返回 `joined=true`

#### Scenario: 客户端预览

- **WHEN** 点击卡片「预览」
- **THEN** 展开详情卡片并可加入或关闭

#### Scenario: 加入后刷新

- **WHEN** 从详情加入服务器
- **THEN** 关闭详情并刷新推荐与目录
