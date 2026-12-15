# Design

- 举报按 `(reporter_id, template_id)` 唯一；重复提交更新原因/说明并合并。
- 平台管理员从 `platform_admin_emails` 解析，存在时创建站内通知。
- 下架后公开列表、公开摘要、按码创建与合并应用均视为不存在。
- 管理员可下架或恢复；举报状态 resolved/rejected。
- 客户端举报弹层固定原因（spam/abuse/fraud/other），补充说明可选。
