# Design

- 收藏时 `position = max + 1`；列表按 `position, created_at` 排序。
- 重排接口允许只提交部分 ID（例如只排当前服务器），按提交顺序写 0..n-1。
- 重复或未收藏 ID 返回 400；变更推送一次 `CHANNEL_FAVORITES_UPDATE`。
- 客户端只交换当前服务器收藏子集，提交所有可解析的收藏 ID；失败恢复原顺序。
- 侧栏按客户端收藏键顺序解析频道，保证与服务端一致。
