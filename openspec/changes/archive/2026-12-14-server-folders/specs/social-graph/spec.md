# Spec Delta

## ADDED Requirements

### Requirement: 服务器文件夹同步

用户 SHALL 能按账号保存服务器文件夹。

#### Scenario: 新建

- **WHEN** 提交合法名称
- **THEN** 返回新文件夹并持久化

#### Scenario: 重名

- **WHEN** 名称与已有文件夹重复
- **THEN** 返回 409

#### Scenario: 成员

- **WHEN** 提交当前用户已加入的服务器 ID
- **THEN** 保存到该文件夹并从其它文件夹移除

#### Scenario: 未加入的服务器

- **WHEN** 提交不存在或未加入的服务器 ID
- **THEN** 返回 400

#### Scenario: 隔离

- **WHEN** 修改他人文件夹
- **THEN** 返回 404

#### Scenario: 折叠

- **WHEN** 提交 collapsed
- **THEN** 保存折叠状态

#### Scenario: 删除

- **WHEN** 删除文件夹
- **THEN** 文件夹消失，服务器回到未分组
