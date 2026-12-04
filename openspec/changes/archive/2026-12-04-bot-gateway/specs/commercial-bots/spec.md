# Spec Delta

## ADDED Requirements

### Requirement: Bot WebSocket Gateway

Bot SHALL 能使用安装令牌连接 WebSocket，并只接收安装服务器内、权限允许的事件。

#### Scenario: 鉴权成功

- **WHEN** Bot 使用有效安装令牌连接 `/ws/bot`
- **THEN** 连接建立并收到 `READY`，包含服务器、权限、intents 与心跳间隔

#### Scenario: 无效令牌

- **WHEN** 使用无效或已撤销令牌连接
- **THEN** 服务端以 4001 关闭，不建立连接

#### Scenario: 权限过滤

- **WHEN** 应用未声明 `READ_MESSAGE_HISTORY`
- **THEN** 不推送 `MESSAGE_CREATE`

#### Scenario: intents 过滤

- **WHEN** 连接指定 `intents=MESSAGE_CREATE`
- **THEN** 只推送 `MESSAGE_CREATE` 类事件

#### Scenario: 跨服务器隔离

- **WHEN** 令牌安装在某服务器
- **THEN** 不会收到其他服务器事件

#### Scenario: 游标补发

- **WHEN** 使用未过期 `since` 重连
- **THEN** 补发游标之后已落库且允许的事件

#### Scenario: 心跳

- **WHEN** Bot 发送 `PING`
- **THEN** 服务端返回 `PONG`

#### Scenario: 令牌撤销

- **WHEN** 管理员撤销或轮换安装令牌
- **THEN** 对应 Bot 连接被摘除

#### Scenario: 旧令牌

- **WHEN** 安装令牌权限为 `NULL`
- **THEN** 按 Bot 用户服务器角色权限过滤事件
