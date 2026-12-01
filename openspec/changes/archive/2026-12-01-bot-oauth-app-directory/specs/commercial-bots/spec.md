# Spec Delta

## ADDED Requirements

### Requirement: Bot 应用目录

开发者 SHALL 能创建、发布与下架 Bot 应用；服务器管理员 MUST 能安装公开应用到本服务器；开发者 MUST 能查看安装并轮换令牌。

#### Scenario: 创建应用

- **WHEN** 开发者创建应用
- **THEN** 返回 client_id 与一次性 client_secret，应用默认未发布

#### Scenario: 发布应用

- **WHEN** 所有者将应用设为 published
- **THEN** 应用出现在公开目录

#### Scenario: 安装应用

- **WHEN** 管理员安装已发布应用到服务器
- **THEN** Bot 加入服务器并创建安装令牌，重复安装幂等

#### Scenario: 权限

- **WHEN** 非管理员安装，或安装未发布且非自己的应用
- **THEN** 返回 403/404

#### Scenario: 查看安装

- **WHEN** 所有者请求应用安装列表
- **THEN** 返回服务器名与安装时间，其他人不可见

#### Scenario: 轮换令牌

- **WHEN** 所有者按服务器轮换令牌
- **THEN** 旧令牌撤销，新令牌只在本次响应返回

#### Scenario: 客户端目录

- **WHEN** 管理员打开集成页
- **THEN** 显示公开应用并可一键安装，已安装显示状态
