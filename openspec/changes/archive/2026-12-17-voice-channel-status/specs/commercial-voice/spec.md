# Spec Delta

## ADDED Requirements

### Requirement: 语音频道状态

服务端 SHALL 支持语音/Stage 频道设置和清空状态文本，并按权限校验、写入审计日志与广播。

#### Scenario: 设置状态

- **WHEN** 有 `SET_VOICE_CHANNEL_STATUS` 或 `MANAGE_CHANNELS` 权限的成员 PATCH 语音频道 `status`
- **THEN** 去除首尾空白后保存（≤100 字）、写入审计并广播 `CHANNEL_UPDATE`

#### Scenario: 清空状态

- **WHEN** 提交空字符串或纯空白
- **THEN** `voice_status` 清空并广播

#### Scenario: 非语音频道

- **WHEN** 对文字/论坛频道调用语音频道状态接口
- **THEN** 返回 404

#### Scenario: 无权限

- **WHEN** 成员既无 `SET_VOICE_CHANNEL_STATUS` 也无 `MANAGE_CHANNELS`
- **THEN** 返回 403，不修改状态

#### Scenario: 长度限制

- **WHEN** 状态超过 100 个字符
- **THEN** 返回 422

#### Scenario: 频道树返回

- **WHEN** 客户端读取服务器频道树
- **THEN** 每个频道返回 `voice_status` 字段（非语音频道为空串）
