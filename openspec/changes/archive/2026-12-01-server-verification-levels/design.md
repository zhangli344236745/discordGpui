# Design

## Context

账号已有 `email_verified` 与 `created_at`；服务器已有 tags/category；发送消息已有权限与慢速模式检查。

## Goals / Non-Goals

**Goals：** 服务器可限制未验证邮箱或新账号发言；配置即时生效。

**Non-Goals：** 手机验证、按频道验证、验证等级影响语音、自动踢出。

## Decisions

- **字段**：`servers.verification_level`，0–3，默认 0。
- **规则**：1 需要邮箱验证；2 还需要账号满 5 分钟；3 需要满 10 分钟。账号年龄按注册时间。
- **执行点**：仅文字频道发送消息；私信、回应、语音不受影响。
- **错误**：403 `FORBIDDEN`，field=`verification`，消息说明缺少的条件。
- **客户端**：概览页四个 chip；点击立即 PATCH，失败回滚。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 新服务器误设严格 | 默认 0，修改需 MANAGE_SERVER |
| 时区 | created_at 统一按 UTC 补齐 |
| 只挡消息不挡其他 | 先覆盖主要滥用面，后续扩展 |
| 无手机验证 | 高等级用 10 分钟替代，文档说明 |
