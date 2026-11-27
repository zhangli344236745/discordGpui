# Spec Delta

## ADDED Requirements

### Requirement: Gateway 缺口恢复

服务端 SHALL 在无法按 `since` 补发事件时通过 READY 告知客户端存在缺口；客户端 MUST 重新拉取
结构与当前会话消息，不能静默接受缺失。

#### Scenario: 游标过期

- **WHEN** 客户端带超过保留窗口的 `since` 重连
- **THEN** READY 返回 `gap=true`、`replayed=false`

#### Scenario: 积压超限

- **WHEN** 待补发事件超过 500 条
- **THEN** 服务端不逐条重放，READY 返回 `gap=true`

#### Scenario: 客户端恢复

- **WHEN** 客户端收到 `gap=true` 的 READY
- **THEN** 刷新会话结构并重新拉取当前频道/私信最近 50 条，缺失消息出现

#### Scenario: 对账不误删

- **WHEN** 最近窗口覆盖本地部分消息
- **THEN** 窗口内以服务端为准，窗口外历史与发送中的乐观消息保留
