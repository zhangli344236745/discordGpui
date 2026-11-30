# Tasks

## 1. 后端

- [x] 1.1 `group_dm_reactions` 模型与迁移
- [x] 1.2 编辑/删除接口与事件
- [x] 1.3 回应增删接口与事件
- [x] 1.4 消息序列化 reactions
- [x] 1.5 测试：编辑权限、回应计数、删除

## 2. 客户端

- [x] 2.1 回应/编辑/删除按群路由
- [x] 2.2 群消息 hydrate reactions
- [x] 2.3 群内工具栏与菜单项裁剪
- [x] 2.4 群回复携带 reply_to
- [x] 2.5 UPDATE/DELETE/REACTION 事件处理

## 3. 验证

- [x] 3.1 `pytest`（133 passed）
- [x] 3.2 `ruff`
- [x] 3.3 `cargo test`（88 passed）
- [x] 3.4 `client-e2e`
- [x] 3.5 `openspec validate group-message-actions --strict`
