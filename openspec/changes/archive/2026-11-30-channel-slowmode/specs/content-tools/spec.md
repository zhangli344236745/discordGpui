# Spec Delta

## ADDED Requirements

### Requirement: 频道慢速模式

文字频道 SHALL 支持 0–21600 秒慢速模式；普通成员在窗口内重复发送 MUST 被拒绝，拥有管理消息或管理频道权限的成员 MUST 豁免。

#### Scenario: 设置慢速

- **WHEN** 管理员将频道慢速设为 60 秒
- **THEN** 频道树返回 `slowmode_seconds=60`，写入审核日志

#### Scenario: 普通成员连续发送

- **WHEN** 普通成员在 60 秒内发送第二条消息
- **THEN** 返回 429，`Retry-After` 为剩余秒数，消息不落库

#### Scenario: 管理员豁免

- **WHEN** 拥有 `MANAGE_CHANNELS` 的成员连续发送
- **THEN** 消息正常创建，不受慢速限制

#### Scenario: 关闭慢速

- **WHEN** 管理员设为 0
- **THEN** 成员可立即连续发送

#### Scenario: 客户端提示

- **WHEN** 用户发送后仍在冷却期
- **THEN** 客户端阻止发送并提示剩余秒数；冷却结束自动恢复

#### Scenario: 设置失败

- **WHEN** 慢速设置请求失败
- **THEN** 客户端回滚本地值并提示错误
