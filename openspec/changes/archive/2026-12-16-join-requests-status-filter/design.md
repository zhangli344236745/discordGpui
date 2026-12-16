# Design

- 状态值沿用服务端 `pending/approved/rejected`，打开设置时重置为待处理。
- `refresh_join_requests` / 加载更多都携带当前状态；只有 pending 状态更新角标总数。
- 列表按状态展示不同尾部：待处理显示通过/拒绝按钮，其它显示状态文字与拒绝理由。
- 切换状态清空旧列表、has_more 与提示。
