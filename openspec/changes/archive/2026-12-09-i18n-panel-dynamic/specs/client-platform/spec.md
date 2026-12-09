# Spec Delta

## ADDED Requirements

### Requirement: 面板动态文案国际化

客户端 SHALL 在英文界面下把面板与通话动态模板显示为英文。

#### Scenario: 数量模板

- **WHEN** 英文界面展示好友数、成员数、频道数或回帖数
- **THEN** 使用英文数量单位与语序

#### Scenario: 时间模板

- **WHEN** 英文界面展示相对时间或通话时长
- **THEN** 使用英文单位（m/h/d、s/min/h）

#### Scenario: 带参标题

- **WHEN** 英文界面展示邀请、搜索结果、语音记录或通知标题
- **THEN** 标题与参数均为英文文案

#### Scenario: 中文界面

- **WHEN** 语言为简体中文
- **THEN** 保持原有中文文案不变

#### Scenario: 回归守卫

- **WHEN** 运行 cargo test
- **THEN** 新增动态模板断言通过，静态直出守卫仍通过
