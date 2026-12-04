# Spec Delta

## ADDED Requirements

### Requirement: 安装权限运行时校验

Bot 令牌 SHALL 受安装授权约束，实际权限 MUST 为安装权限与服务器角色权限的交集。

#### Scenario: 有发送权限

- **WHEN** 应用安装时授予 `SEND_MESSAGES`，令牌向该服务器频道发消息
- **THEN** 消息正常创建

#### Scenario: 缺少发送权限

- **WHEN** 应用只授予 `VIEW_CHANNEL`，令牌尝试发消息
- **THEN** 返回 403 且消息不落库

#### Scenario: 缺少附件权限

- **WHEN** 令牌只有 `SEND_MESSAGES`，请求携带附件
- **THEN** 返回 403 并提示缺少 `ATTACH_FILES`

#### Scenario: 跨服务器使用

- **WHEN** 令牌向未安装该应用的服务器发消息
- **THEN** 返回 404

#### Scenario: 轮换令牌

- **WHEN** 开发者轮换安装令牌
- **THEN** 新令牌继承原安装权限

#### Scenario: 旧令牌兼容

- **WHEN** 安装令牌权限为 `NULL`
- **THEN** 不做安装级限制，沿用服务器角色权限
