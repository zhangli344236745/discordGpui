# Spec Delta

## ADDED Requirements

### Requirement: 定时消息自定义延迟

定时消息弹层 SHALL 支持输入自定义分钟数并创建定时消息；非法值 MUST 提示范围且不创建。

#### Scenario: 自定义 2 小时

- **WHEN** 用户输入 `120` 并点击定时
- **THEN** 按当前输入内容创建 120 分钟后的定时消息

#### Scenario: 边界值

- **WHEN** 用户输入 `1` 或 `43200`
- **THEN** 允许创建

#### Scenario: 非法值

- **WHEN** 用户输入 `0`、`43201` 或非数字
- **THEN** 提示输入 1–43200 分钟，不创建

#### Scenario: 成功后清空

- **WHEN** 自定义定时创建成功
- **THEN** 消息输入框与自定义分钟输入框均被清空

#### Scenario: 离线

- **WHEN** 客户端离线时使用自定义延迟
- **THEN** 提示需要在线连接，不创建
