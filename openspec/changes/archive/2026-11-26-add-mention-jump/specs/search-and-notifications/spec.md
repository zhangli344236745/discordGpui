# Spec Delta

## ADDED Requirements

### Requirement: 会话内提及导航

客户端 SHALL 统计当前会话中提及本人、`@everyone` 或 `@here` 的消息，并允许用户按顺序跳转到上一条 / 下一条提及。

#### Scenario: 显示提及数

- **WHEN** 当前频道/私信存在 `@我`、`@everyone` 或 `@here` 的消息
- **THEN** 标题栏显示「@N」入口，N 为当前已加载消息中的提及条数

#### Scenario: 循环下一条

- **WHEN** 用户按 Alt+↓ 或点击「@N」
- **THEN** 滚动到当前消息之后的下一条提及并高亮；到头后回到第一条

#### Scenario: 上一条

- **WHEN** 用户按 Alt+↑
- **THEN** 滚动到当前提及之前的上一条；未开始定位时跳到最后一条

#### Scenario: 避免误命中

- **WHEN** 正文包含 `@demolition` 而用户名是 `demo`
- **THEN** 该消息不计入提及；`@demo你好` 仍算命中
