# Design

- 批量查询按目标显示名、创建时间倒序排序；与单成员接口共用 `author_id`/`days` 过滤语义。
- CSV 列：`target_id,target_name,created_at,author,content`，复用 `_csv_cell` 转义。
- 客户端复制当前返回的全部备注（最多 5000）到剪贴板，避免文件对话框阻塞。
- 失败/无权限/离线在成员页显示提示。
