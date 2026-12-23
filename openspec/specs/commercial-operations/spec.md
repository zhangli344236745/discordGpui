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

### Requirement: 基础安全响应头

所有 HTTP 响应 MUST 包含 nosniff、禁止 iframe、no-referrer、Permissions-Policy 与 CSP；API 响应 MUST 禁止缓存。

#### Scenario: API 响应

- **WHEN** 客户端请求 `/api/v1/health`
- **THEN** 返回 nosniff、DENY、no-referrer、CSP 与 `Cache-Control: no-store`

#### Scenario: HTTPS

- **WHEN** 请求经 HTTPS 或 `X-Forwarded-Proto: https` 到达
- **THEN** 响应包含 HSTS

#### Scenario: HTTP 开发

- **WHEN** 本机 HTTP 开发请求
- **THEN** 不添加 HSTS，避免锁死浏览器

### Requirement: 高风险接口滥用防护

注册、忘记密码、重置密码、验证邮件与支持工单 MUST 按滑动窗口限流，超限返回 429 与 Retry-After。

#### Scenario: 注册刷号

- **WHEN** 同一 IP 超过注册阈值
- **THEN** 返回 429，后续请求在窗口结束前被拒绝

#### Scenario: 找回密码刷邮件

- **WHEN** 同一 IP 超过找回阈值
- **THEN** 返回 429，不发送邮件

#### Scenario: 工单刷屏

- **WHEN** 同一用户超过工单阈值
- **THEN** 返回 429

#### Scenario: 阈值可配置

- **WHEN** 运维调整配置
- **THEN** 限流按新阈值生效，无需改代码

### Requirement: 未处理错误聚合与告警

服务端 MUST 聚合未处理错误、保留有限条数，并在配置后推送告警；错误上报失败 MUST NOT 影响原错误响应。

#### Scenario: 相同错误聚合

- **WHEN** 同一路径抛出相同类型与消息的异常两次
- **THEN** `error_events` 只有一个指纹，count 为 2

#### Scenario: 运维查询

- **WHEN** 携带正确 `X-Ops-Token` 请求 `/ops/errors`
- **THEN** 返回最近 50 条聚合错误与请求/追踪 id

#### Scenario: 未授权查询

- **WHEN** 未配置 OPS_TOKEN 或 token 错误
- **THEN** 返回 404，不泄露错误信息

#### Scenario: 告警冷却

- **WHEN** 同一指纹在冷却期内再次发生
- **THEN** 不重复推送 Webhook

#### Scenario: 上报失败

- **WHEN** 错误入库或 Webhook 调用失败
- **THEN** 原始 500 响应仍正常返回

#### Scenario: 保留上限

- **WHEN** 错误条目超过 `ERROR_EVENT_LIMIT`
- **THEN** 删除最久未出现的记录

### Requirement: 运营数据看板

平台管理员 SHALL 查看运营总览。

#### Scenario: 用户指标

- **WHEN** 请求近 7 天总览
- **THEN** 返回总用户、新增用户与活跃用户

#### Scenario: 消息趋势

- **WHEN** 请求总览
- **THEN** 返回每日消息数与活跃用户，空日期补 0

#### Scenario: 服务器与举报

- **WHEN** 请求总览
- **THEN** 返回服务器总数、公开服务器数与待处理举报

#### Scenario: 存储

- **WHEN** 请求总览
- **THEN** 返回附件存储总字节

#### Scenario: Top 服务器

- **WHEN** 请求总览
- **THEN** 返回消息量前 10 服务器

#### Scenario: 权限

- **WHEN** 非平台管理员请求
- **THEN** 返回 403

#### Scenario: 时间窗

- **WHEN** 请求 `days=0` 或大于 90
- **THEN** 返回 422

### Requirement: 服务可用率与 SLA 报表

系统 SHALL 保存健康采样并计算可用率。

#### Scenario: 定期采样

- **WHEN** 后台任务运行
- **THEN** 每个组件按固定间隔写入采样状态

#### Scenario: 可用率

- **WHEN** 请求近 30 天 SLA
- **THEN** 返回每组件检查数、可用率与最近状态

#### Scenario: 降级次数

- **WHEN** 组件从正常变为降级
- **THEN** 计入一次 incident

#### Scenario: 每日趋势

- **WHEN** 请求 SLA
- **THEN** 返回从窗口起始日补齐的每日可用率

#### Scenario: 无数据

- **WHEN** 组件没有采样
- **THEN** 返回 checks=0 且客户端显示暂无采样

#### Scenario: 保留期

- **WHEN** 采样超过 90 天
- **THEN** 后台清理旧数据

### Requirement: SLA 与运营数据导出

支持页与运营看板 SHALL 支持导出汇报数据。

#### Scenario: SLA CSV

- **WHEN** 点击「导出 CSV」
- **THEN** 组件与每日可用率复制为 CSV

#### Scenario: 服务周报

- **WHEN** 点击「复制周报」
- **THEN** Markdown 周报包含窗口、组件可用率与每日数据

#### Scenario: 运营 CSV

- **WHEN** 在运营看板点击「导出 CSV」
- **THEN** 指标、每日趋势与 Top 服务器复制为 CSV

#### Scenario: 无数据

- **WHEN** 尚未加载数据
- **THEN** 提示暂无可导出数据，不复制空内容

#### Scenario: 无采样

- **WHEN** SLA 组件没有采样
- **THEN** 导出/周报标注暂无采样

### Requirement: SLA 降级通知

系统 SHALL 在服务整体降级与恢复时通知平台管理员。

#### Scenario: 开始降级

- **WHEN** 采样从 operational 变为 degraded
- **THEN** 创建降级事件并通知平台管理员

#### Scenario: 持续降级

- **WHEN** 状态仍为 degraded
- **THEN** 不重复创建事件或通知

#### Scenario: 恢复

- **WHEN** 状态恢复 operational
- **THEN** 关闭事件并发送恢复通知

#### Scenario: 持续时间

- **WHEN** 降级恢复
- **THEN** 事件记录结束时间与持续分钟

#### Scenario: 事件查询

- **WHEN** 请求 SLA
- **THEN** 返回最近 20 条降级事件

#### Scenario: 客户端展示

- **WHEN** 打开支持页
- **THEN** 显示最近 5 次降级、进行中状态与时长

### Requirement: SLA 外部告警

系统 SHALL 支持通过邮件与 Webhook 发送 SLA 告警。

#### Scenario: 降级邮件

- **WHEN** 服务进入降级且邮件未关闭
- **THEN** 平台管理员收到降级邮件

#### Scenario: 恢复邮件

- **WHEN** 服务恢复
- **THEN** 平台管理员收到恢复邮件

#### Scenario: Webhook 降级

- **WHEN** 配置 Webhook URL 且服务降级
- **THEN** POST `sla.degraded` JSON

#### Scenario: Webhook 恢复

- **WHEN** 服务恢复
- **THEN** POST `sla.recovered` JSON，包含持续分钟

#### Scenario: 签名

- **WHEN** 配置 Webhook secret
- **THEN** 请求携带 HMAC-SHA256 签名头

#### Scenario: 外呼失败

- **WHEN** 邮件或 Webhook 不可用
- **THEN** 采样与事件记录继续，不重复通知

### Requirement: 我的工单搜索

客户端 SHALL 在支持与状态页的「我的工单」列表提供关键词搜索。

#### Scenario: 过滤工单

- **WHEN** 用户在搜索框输入关键字
- **THEN** 只显示主题或正文包含该关键字（不区分大小写、忽略首尾空白）的工单

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的工单
- **THEN** 显示「没有匹配的工单。」；清空关键字后恢复显示全部工单
