# Spec Delta

## ADDED Requirements

### Requirement: 服务器栏未读角标

客户端 SHALL 在服务器栏展示未读提示。

#### Scenario: 服务器未读

- **WHEN** 服务器下有未读频道
- **THEN** 图标右下角显示未读总数

#### Scenario: 静音服务器

- **WHEN** 服务器默认通知级别为「无」
- **THEN** 角标使用灰色

#### Scenario: 收起文件夹

- **WHEN** 文件夹收起且成员有未读
- **THEN** 文件夹图标显示聚合未读数

#### Scenario: 成员全部静音

- **WHEN** 收起文件夹内所有服务器都静音
- **THEN** 聚合角标使用灰色

#### Scenario: 展开文件夹

- **WHEN** 文件夹展开
- **THEN** 不显示聚合角标，成员图标各自显示未读
