# Design

- 复用 `refresh_join_requests_badge`：拉取结果同时更新数量与列表。
- 概览卡片展示待处理数量与前 3 位申请人名称；0 条显示空状态。
- 按钮调用现有 `select_server_settings_section(JoinRequests)`，复用列表刷新。
- 打开服务器设置时先清空旧列表，避免显示上一服务器数据。
