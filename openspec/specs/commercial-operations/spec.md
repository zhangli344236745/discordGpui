# commercial-operations Specification

## Purpose

建立商用运维基线：暴露请求量、延迟、错误率与实时连接数等 Prometheus 指标，输出带 request_id
与 trace 关联的结构化日志，提供 CI 流水线与可回滚的镜像发布，配套数据库与对象存储的备份恢复、
压力测试脚本和容量基线，使服务可监控、可回滚并支持容量规划。

## Requirements

### Requirement: 指标暴露

系统 SHALL 暴露 Prometheus 指标，包括请求量、延迟、错误率、WS 连接数、消息吞吐与队列积压。

#### Scenario: 抓取指标

- **WHEN** Prometheus 抓取 metrics 端点
- **THEN** 得到上述核心指标

#### Scenario: 告警阈值

- **WHEN** 错误率超过阈值
- **THEN** 提供可配置的告警规则示例

### Requirement: 结构化日志与追踪

系统 SHALL 输出结构化日志并携带 request_id。关键链路 MUST 支持分布式追踪。

#### Scenario: 请求追踪

- **WHEN** 查看某请求日志
- **THEN** 可通过 request_id 串起网关、业务与数据库日志

#### Scenario: 敏感信息脱敏

- **WHEN** 日志输出请求
- **THEN** token 与密码不出现

### Requirement: CI/CD

项目 SHALL 提供 CI 流水线，自动执行 lint、测试、构建、镜像与部署演练。主干 MUST 保持绿色。

#### Scenario: 提交触发

- **WHEN** 推送到主干
- **THEN** CI 自动运行全部检查并发布镜像

#### Scenario: 失败阻断

- **WHEN** 任一检查失败
- **THEN** 流水线标记失败且不部署

### Requirement: 压测与容量

系统 SHALL 提供压测脚本与基线报告，包含并发连接、消息吞吐与附件上传容量。

#### Scenario: 消息压测

- **WHEN** 运行消息压测脚本
- **THEN** 输出 P95 延迟与最大稳定吞吐

#### Scenario: 扩容验证

- **WHEN** 增加实例数量
- **THEN** 吞吐按预期提升且无事件丢失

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
