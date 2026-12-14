# Spec Delta

## ADDED Requirements

### Requirement: 文件夹颜色选择与展示

客户端 SHALL 展示并允许修改文件夹颜色。

#### Scenario: 服务器栏

- **WHEN** 文件夹有颜色
- **THEN** 标题胶囊与卡片边框使用该颜色

#### Scenario: 选中

- **WHEN** 文件夹内有当前服务器
- **THEN** 卡片边框使用强调色

#### Scenario: 设置页

- **WHEN** 点击色板颜色
- **THEN** 立即更新并同步服务端

#### Scenario: 失败

- **WHEN** 颜色同步失败
- **THEN** 恢复原色并提示

#### Scenario: 旧快照

- **WHEN** 本地快照没有颜色
- **THEN** 使用默认颜色
