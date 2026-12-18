# Spec Delta

## ADDED Requirements

### Requirement: 语音邀请汇总与最近记录清空

客户端 SHALL 在语音邀请面板展示本次会话已邀请人数，并允许清空最近邀请记录。

#### Scenario: 已邀请汇总

- **WHEN** 本次语音会话已有成功邀请的好友
- **THEN** 邀请面板标题旁显示「已邀请 N 位」（英文界面 `Invited N`）；无已邀请时不显示

#### Scenario: 清空最近邀请

- **WHEN** 用户点击「最近邀请」旁的「清空最近」
- **THEN** 最近邀请列表与持久化记录清空，本次会话已邀请状态保持不变
