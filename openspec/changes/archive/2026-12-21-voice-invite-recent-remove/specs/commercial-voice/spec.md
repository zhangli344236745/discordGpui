# Spec Delta

## ADDED Requirements

### Requirement: 最近邀请单条移除

客户端 SHALL 允许在语音邀请面板逐条移除最近邀请记录。

#### Scenario: 移除单条

- **WHEN** 用户点击某条最近邀请右侧的 ×
- **THEN** 只移除该好友的最近邀请记录并持久化，不触发邀请请求，其余最近邀请与本次会话已邀请状态保持不变
