# Spec Delta

## ADDED Requirements

### Requirement: 网络波动不清除登录态

客户端 SHALL 只在收到明确的鉴权失败（401/403）时清除本地会话；网络错误、超时、解码错误与 5xx MUST NOT 删除 session 文件或跳回登录页。

#### Scenario: 后端重启

- **WHEN** 服务端短暂重启导致 Gateway 刷新 token 请求连接失败
- **THEN** 客户端保留 refresh token 与会话文件，提示实时连接暂不可用

#### Scenario: 断网

- **WHEN** 设备离线时 Gateway 触发刷新
- **THEN** 不登出，恢复网络后仍可用原账号继续

#### Scenario: 令牌真的失效

- **WHEN** 刷新返回 401 或 403
- **THEN** 清空会话并回到登录页

#### Scenario: 5xx

- **WHEN** 刷新返回 500/502 等服务器错误
- **THEN** 视为暂时故障，不删除本地会话
