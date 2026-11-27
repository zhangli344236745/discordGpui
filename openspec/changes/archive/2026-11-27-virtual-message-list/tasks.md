# Tasks

## 1. 列表化

- [x] 1.1 `ListState`（Bottom/800px）与同步 `sync_chat_list`
- [x] 1.2 消息行提取为 `message_row`，分隔线/分组/间距行内化
- [x] 1.3 可见下标数组与搜索过滤 reset
- [x] 1.4 列表项内通过 `WeakEntity::update` 复用行构建

## 2. 滚动与定位

- [x] 2.1 贴底判断、滚动事件记录顶部下标
- [x] 2.2 打开会话/未读/搜索跳转延后到列表同步后
- [x] 2.3 pending 定位期间不自动已读
- [x] 2.4 追加/前插/裁剪 splice 保持锚点
- [x] 2.5 编辑与预览更新单项 remeasure
- [x] 2.6 boot 传递 `active_has_more`

## 3. 验证

- [x] 3.1 `cargo test`（88 passed）
- [x] 3.2 `client-e2e`
- [x] 3.3 真机 60 条频道贴底、历史按钮、实时新消息截图
- [x] 3.4 `openspec validate virtual-message-list --strict`
