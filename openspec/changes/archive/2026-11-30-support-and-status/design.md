# Design

## Context

帮助中心为静态文章；`/health` 已有数据库与 LiveKit 检查；用户设置已有账户/隐私/数据页。

## Goals / Non-Goals

**Goals：** 用户可提交并查看自己的工单；可看到核心组件状态。

**Non-Goals：** 客服回复线程、工单分配/优先级、状态事件历史、外部状态页托管。

## Decisions

- **模型**：`support_tickets(user_id, category, subject, body, status, created_at, updated_at)`。
- **接口**：创建校验分类（bug/account/security/other）与长度；列表只返回本人的最近 50 条。
- **状态**：公开 `/status` 聚合 API/DB/实时网关/语音/媒体；数据库异常或 LiveKit 未配置为 degraded。
- **客户端**：设置新增「支持与状态」，进入时并发拉取状态与工单；提交后刷新列表。
- **隐私**：状态接口不返回用户或连接明细，只返回组件与连接数。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 垃圾工单 | 需要登录；后续可加频率限制 |
| 客服无后台 | 当前通过数据库/运维处理，后续可加工单管理 |
| 状态不持久 | 实时探测，不伪造历史 |
| 邮件联系 | 使用账号邮箱，不额外收集联系方式 |
