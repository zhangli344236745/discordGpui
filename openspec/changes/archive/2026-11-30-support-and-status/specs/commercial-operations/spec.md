# Spec Delta

## ADDED Requirements

### Requirement: 客户支持与状态页

客户端 MUST 提供服务状态与工单入口；服务端 MUST 只允许用户查看自己的工单，并公开核心组件状态。

#### Scenario: 查看服务状态

- **WHEN** 用户打开「支持与状态」
- **THEN** 显示 API、数据库、实时网关、语音与附件组件状态

#### Scenario: 组件降级

- **WHEN** 数据库检查失败或语音未配置
- **THEN** 对应组件显示 degraded，总体状态为 degraded

#### Scenario: 提交工单

- **WHEN** 用户填写分类、标题与描述并提交
- **THEN** 创建 open 工单并出现在「我的工单」

#### Scenario: 校验失败

- **WHEN** 标题少于 3 字或描述少于 5 字
- **THEN** 客户端阻止提交并提示；服务端同样校验

#### Scenario: 工单隔离

- **WHEN** 用户请求工单列表
- **THEN** 只返回自己的工单，不包含他人数据

#### Scenario: 未登录

- **WHEN** 未登录请求工单接口
- **THEN** 返回 401；状态接口保持公开
