# Spec Delta

## ADDED Requirements

### Requirement: 首屏独立请求并发

首屏同步 SHALL 并发请求互不依赖的账号、服务器列表、通知与书签，任一失败 MUST 与串行实现一样返回错误。

#### Scenario: 正常启动

- **WHEN** 客户端开始首屏同步
- **THEN** 四个独立请求同时发出，等待最慢一个返回

#### Scenario: 单个请求失败

- **WHEN** 账号、服务器、通知或书签任一失败
- **THEN** 首屏同步失败并进入既有错误处理，不应用部分数据

#### Scenario: 后续顺序

- **WHEN** 四个请求完成
- **THEN** 服务器结构、成员、角色与权限仍按原顺序拉取并水合
