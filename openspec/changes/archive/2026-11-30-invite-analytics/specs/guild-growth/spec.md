# Spec Delta

## ADDED Requirements

### Requirement: 邀请增长分析

系统 SHALL 记录成员通过邀请首次加入的事件，并向 `MANAGE_SERVER` 提供累计、去重与近 7 天增长。

#### Scenario: 首次接受邀请

- **WHEN** 新成员通过邀请码加入服务器
- **THEN** 新增一条 invite_use，邀请 `uses` 加一

#### Scenario: 重复接受

- **WHEN** 已是成员的用户的再次接受同一邀请
- **THEN** 不新增 invite_use，分析总数不变

#### Scenario: 汇总数据

- **WHEN** 管理员请求邀请分析
- **THEN** 返回累计加入、去重用户与近 7 天数量

#### Scenario: 邀请码表现

- **WHEN** 分析包含多条邀请
- **THEN** 每条返回加入次数、去重用户、创建者与最近加入时间

#### Scenario: 无权限

- **WHEN** 非管理员请求邀请分析
- **THEN** 返回 403

#### Scenario: 客户端展示

- **WHEN** 管理员打开邀请设置页
- **THEN** 显示增长汇总与邀请码表现，空记录给出提示
