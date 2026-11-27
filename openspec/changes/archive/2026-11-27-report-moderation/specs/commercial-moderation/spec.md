# Spec Delta

## ADDED Requirements

### Requirement: 举报频道消息

客户端 SHALL 允许成员在服务器频道举报消息，填写原因与可选说明；服务端 MUST 校验目标存在并合并重复举报。

#### Scenario: 提交举报

- **WHEN** 用户在消息菜单选择「举报消息」，填写原因并提交
- **THEN** 返回成功提示，举报进入待处理队列

#### Scenario: 原因过短

- **WHEN** 原因少于 2 个字
- **THEN** 客户端阻止提交并提示

#### Scenario: 私信消息

- **WHEN** 用户在私信消息菜单
- **THEN** 不显示举报入口

### Requirement: 举报审核队列

服务器设置 SHALL 为有 `MANAGE_MESSAGES` 的成员展示举报列表，支持待处理/全部筛选与处置动作。

#### Scenario: 查看待处理

- **WHEN** 管理员进入「举报」页
- **THEN** 默认加载 pending 列表，展示目标、举报人、次数、原因与详情

#### Scenario: 解决并删除

- **WHEN** 管理员对消息举报点击「解决并删除消息」
- **THEN** 消息被软删，举报状态变为 resolved，举报人收到通知

#### Scenario: 驳回/升级

- **WHEN** 管理员点击驳回或升级
- **THEN** 状态变为 rejected/escalated，列表刷新

#### Scenario: 无权限

- **WHEN** 普通成员打开该页
- **THEN** 显示加载失败/无权限提示，不影响其它设置页
