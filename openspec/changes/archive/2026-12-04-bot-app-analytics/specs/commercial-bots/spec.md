# Spec Delta

## ADDED Requirements

### Requirement: 应用安装与使用分析

应用所有者 SHALL 能查看安装与消息使用分析。

#### Scenario: 安装统计

- **WHEN** 应用安装在 2 个服务器且令牌有效
- **THEN** 返回总安装 2、活跃安装 2

#### Scenario: 轮换不重复计数

- **WHEN** 同一服务器轮换过令牌
- **THEN** 安装数仍按服务器计为 1

#### Scenario: 消息统计

- **WHEN** Bot 在安装服务器内发送消息
- **THEN** 消息总数与每日序列包含这些消息

#### Scenario: 时间窗口

- **WHEN** 请求 `days=30`
- **THEN** 返回 30 天每日序列，消息只统计窗口内

#### Scenario: 非所有者

- **WHEN** 非应用所有者请求分析
- **THEN** 返回 404

#### Scenario: 非法天数

- **WHEN** `days` 小于 1 或大于 90
- **THEN** 返回 422
