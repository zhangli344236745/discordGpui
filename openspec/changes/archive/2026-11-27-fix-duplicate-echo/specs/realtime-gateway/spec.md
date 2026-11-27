# Spec Delta

## ADDED Requirements

### Requirement: 回显与乐观消息去重

客户端 SHALL 用服务端消息 id 或客户端 `client_nonce` 关联乐观消息、网关回显与 HTTP 响应；
同一消息在任意到达顺序下 MUST 只保留一条。

#### Scenario: 回显先到

- **WHEN** 发送后网关回显先于 HTTP 响应到达
- **THEN** 回显按 nonce 覆盖乐观消息，响应按 id/nonce 再覆盖同一位置，列表只有一条

#### Scenario: 响应先到

- **WHEN** HTTP 响应先到、回显后到
- **THEN** 回显按 id 覆盖，不新增第二条

#### Scenario: 私信

- **WHEN** 私信发送的乐观消息、回显与响应先后到达
- **THEN** 同样只保留一条，且 `client_nonce` 在序列化中可见

#### Scenario: 历史重复

- **WHEN** 本地快照已存在同 id 或同 nonce 的重复消息
- **THEN** 启动后自动去重，优先保留带服务端 id 的副本

### Requirement: 投票幂等

创建投票 SHALL 支持 `client_nonce`；相同 nonce 的重复请求 MUST 返回已有投票消息而不是新建。

#### Scenario: 重试创建投票

- **WHEN** 客户端用同一 nonce 重试创建投票
- **THEN** 返回同一 `id` 与 poll，频道内只有一条投票消息

#### Scenario: 乐观投票

- **WHEN** 投票响应到达
- **THEN** 按 nonce 替换本地乐观投票消息，不产生重复
