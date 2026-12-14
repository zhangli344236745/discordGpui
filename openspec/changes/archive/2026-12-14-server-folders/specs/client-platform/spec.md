# Spec Delta

## ADDED Requirements

### Requirement: 服务器文件夹分组

客户端 SHALL 在服务器栏按文件夹分组展示服务器。

#### Scenario: 分组渲染

- **WHEN** 服务器属于文件夹
- **THEN** 文件夹内展示其成员，未分组服务器保持原位置

#### Scenario: 折叠

- **WHEN** 点击文件夹标题
- **THEN** 折叠或展开并同步状态

#### Scenario: 设置页

- **WHEN** 打开「服务器文件夹」
- **THEN** 可新建、重命名、删除文件夹并切换成员

#### Scenario: 互斥

- **WHEN** 把服务器加入另一个文件夹
- **THEN** 自动从原文件夹移除

#### Scenario: 离线

- **WHEN** 无法连接服务端
- **THEN** 使用本地快照并允许本地修改

#### Scenario: 同步失败

- **WHEN** 文件夹修改失败
- **THEN** 回滚本地状态并提示
