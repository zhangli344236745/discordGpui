# Spec Delta

## ADDED Requirements

### Requirement: 聊天列表滚动回调安全

客户端 SHALL 在聊天虚拟列表滚动回调中避免重入列表状态，防止 `RefCell` 重入 panic。

#### Scenario: 用户滚动聊天区

- **WHEN** 聊天列表收到滚动事件并触发滚动处理器
- **THEN** 处理器仅使用滚动事件提供的可见范围、总数与跟随状态判断是否在底部，不调用 `ListState` 的借用方法

#### Scenario: 滚动到底部

- **WHEN** 可见范围到达最后一条消息或列表处于跟随尾部状态
- **THEN** 视为位于底部并按原逻辑清除滚动记忆与标记当前会话已读
