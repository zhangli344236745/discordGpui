# Design

- `join_requests_pending` 只对应当前活跃服务器；打开服务器设置时重置并静默拉取（403 不提示）。
- 列表刷新成功时同步数量；审批/拒绝后刷新列表。
- 通知水合后若存在当前服务器的 `ServerJoinRequests` 目标通知，刷新角标或列表。
- 侧栏角标复用 `unread_badge`，与选中勾可同时显示。
