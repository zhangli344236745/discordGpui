# Spec Delta

## ADDED Requirements

### Requirement: 服务器设置动态补充英文化

客户端 SHALL 在 English 下翻译服务器设置剩余动态统计。

#### Scenario: 权限模板对比

- **WHEN** 显示模板版本、新增或缺失角色
- **THEN** 使用英文标签，角色名保持原文

#### Scenario: 值班

- **WHEN** 显示当前轮班/兜底或空档时长
- **THEN** 使用英文

#### Scenario: 集成

- **WHEN** 显示 token/URL 提示、命令调用次数或峰值
- **THEN** 使用英文

#### Scenario: 邀请增长

- **WHEN** 显示邀请人数/次数、累计加入、去重用户或上限
- **THEN** 使用英文

#### Scenario: 审计与成员

- **WHEN** 显示审计总条数、筛选计数或成员全部计数
- **THEN** 使用英文

#### Scenario: 未覆盖文案

- **WHEN** 动态字符串尚未分支
- **THEN** 回退中文，不影响功能
