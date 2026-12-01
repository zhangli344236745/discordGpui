# Design

## Context

`unhandled` 异常处理器只记录日志并返回 500；`ops` 已提供 request_id/trace_id；`settings` 已有环境变量配置模式。

## Goals / Non-Goals

**Goals：** 500 自动聚合、可查询、可告警；不影响原始错误处理。

**Non-Goals：** 外部 Sentry SDK、堆栈符号化、告警升级策略、错误详情页面。

## Decisions

- **指纹**：`SHA256(kind|path|message)[:32]`，相同错误累加 count。
- **写入**：`record()` 独立 Session，失败只记日志，绝不覆盖原始异常。
- **保留**：新建指纹时按 `last_seen` 保留最近 N 条，删除更旧记录。
- **查询**：`GET /ops/errors` 要求 `X-Ops-Token` 与 `OPS_TOKEN` 常量时间比较；未配置时 404。
- **告警**：Webhook POST `{"text": ...}`，同一指纹在冷却期内只发一次。
- **上下文**：保存 request_id 与 trace_id，便于和 JSON 日志关联。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 错误风暴写库 | 同指纹聚合，仅计数更新 |
| 告警风暴 | 指纹冷却 + 固定 Webhook |
| 敏感信息进错误 | message 截断；不记录请求体/凭证 |
| OPS_TOKEN 泄露 | 建议随机 32 字节；未配置则接口关闭 |
