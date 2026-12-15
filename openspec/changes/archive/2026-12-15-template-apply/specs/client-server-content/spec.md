# Spec Delta

## ADDED Requirements

### Requirement: 模板应用选择器

客户端 SHALL 允许从模板详情把结构应用到已有服务器。

#### Scenario: 打开

- **WHEN** 在模板详情点击「应用到服务器」
- **THEN** 展示我加入的服务器列表

#### Scenario: 应用

- **WHEN** 点击某个服务器
- **THEN** 调用合并接口并显示结果

#### Scenario: 当前服务器

- **WHEN** 应用到当前服务器
- **THEN** 成功后刷新频道结构

#### Scenario: 失败

- **WHEN** 无管理权限或网络失败
- **THEN** 显示对应提示
