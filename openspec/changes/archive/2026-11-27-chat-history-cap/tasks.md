# Tasks

## 1. 渲染优化

- [x] 1.1 `current_messages_slice` 只读访问
- [x] 1.2 消息渲染改用切片
- [x] 1.3 滚动索引定位改用切片

## 2. 驻留上限

- [x] 2.1 频道 600 条上限与贴底裁剪
- [x] 2.2 裁剪后 `has_more=true` 可重新加载
- [x] 2.3 私信不裁剪（暂无历史分页）
- [x] 2.4 `trim_history` 单元测试

## 3. 验证

- [x] 3.1 `cargo test`（86 passed）
- [x] 3.2 `client-e2e`
- [x] 3.3 `openspec validate chat-history-cap --strict`
