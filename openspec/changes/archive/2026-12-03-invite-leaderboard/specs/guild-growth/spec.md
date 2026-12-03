# Spec Delta

## ADDED Requirements

### Requirement: 邀请排行榜

邀请分析 SHALL 返回按邀请创建者聚合的排行榜，客户端 MUST 展示前 5 名。

#### Scenario: 单创建者

- **WHEN** 某成员创建的邀请带来 1 名新成员
- **THEN** 排行榜首名为该成员，加入 1、去重用户 1

#### Scenario: 排序

- **WHEN** 多个创建者有不同加入人数
- **THEN** 按加入人数降序，其次去重用户数

#### Scenario: 空数据

- **WHEN** 服务器没有邀请使用记录
- **THEN** 排行榜为空数组，客户端显示占位提示

#### Scenario: 兼容旧字段

- **WHEN** 客户端读取邀请分析
- **THEN** 原有 total_joins / unique_users / invites 字段保持可用
