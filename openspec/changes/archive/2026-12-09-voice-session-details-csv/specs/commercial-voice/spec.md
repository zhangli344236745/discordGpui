# Spec Delta

## ADDED Requirements

### Requirement: 语音会话明细导出

管理员 SHALL 能把筛选后的全部语音会话明细导出为 CSV。

#### Scenario: 导出全部

- **WHEN** 管理员点击「导出明细 CSV」并选择保存位置
- **THEN** 客户端分页拉取当前筛选下的全部会话并写入 CSV

#### Scenario: 筛选联动

- **WHEN** 当前存在时间范围、频道或成员筛选
- **THEN** 导出的明细只包含匹配的会话

#### Scenario: 分页失败

- **WHEN** 任一分页请求失败
- **THEN** 中止导出、不写入不完整文件，并显示错误提示

#### Scenario: 无数据

- **WHEN** 当前筛选没有会话
- **THEN** 提示没有可导出的内容

#### Scenario: 防重复

- **WHEN** 导出正在进行
- **THEN** 重复点击不会启动新的导出

#### Scenario: 字段转义

- **WHEN** 用户名或频道名包含逗号、双引号或换行
- **THEN** CSV 字段按规则转义，不破坏列结构
