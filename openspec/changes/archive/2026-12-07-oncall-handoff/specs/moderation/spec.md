# Spec Delta

## ADDED Requirements

### Requirement: 值班交接提醒

系统 SHALL 在轮班开始与结束时通知值班人，并向下一班发送交接提醒。

#### Scenario: 轮班开始

- **WHEN** 当前时间进入某轮班区间
- **THEN** 该值班人收到「值班开始」通知，且只收到一次

#### Scenario: 轮班结束

- **WHEN** 某轮班结束
- **THEN** 原值班人收到「值班结束」通知，且只收到一次

#### Scenario: 交接给下一班

- **WHEN** 轮班结束且当前解析出不同值班人
- **THEN** 下一班收到「值班交接」通知

#### Scenario: 同人连班

- **WHEN** 结束班次与下一班为同一人
- **THEN** 不发送交接通知

#### Scenario: 兜底值班

- **WHEN** 轮班结束后没有新轮班但设置了兜底值班人
- **THEN** 兜底值班人收到交接通知

#### Scenario: 扫描幂等

- **WHEN** 同一轮班已被通知过开始/结束
- **THEN** 后续扫描不再重复通知
