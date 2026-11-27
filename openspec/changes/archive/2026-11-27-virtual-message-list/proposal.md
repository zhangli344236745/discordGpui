# Proposal

## Why

此前只做了「600 条上限 + 渲染零拷贝」，长会话仍会为每条消息构建完整元素树；用户选择继续完成
真正的消息虚拟滚动。

## What Changes

- 聊天区改用 GPUI `ListState`（测高列表，底部对齐，800px 过扫描）：
  - 只构建可见范围的消息行；行构建在 `Entity::update` 中复用现有 `message_row`；
  - 消息行提取为 `message_row(app, cx, window, index, previous)`，分组、未读分隔线、行间距在行内处理。
- 列表同步 `sync_chat_list`：
  - 会话/搜索条件变化 → `reset`；
  - 追加、前插、贴底裁剪 → `splice`，保持滚动锚点；
  - 同条数但最后一条 id 变化（乐观消息拿到服务端 id）→ 替换最后一项重新测量。
- 消息编辑/链接预览到达 → `replace_message` / `update_dm_message` 后 `remeasure_items` 单项。
- 滚动行为迁移：
  - 贴底判断用 `is_scrolled_to_end`；
  - 滚动事件用 `set_scroll_handler` 记录顶部下标并触发已读；
  - 打开会话/搜索跳转改为 `pending_chat_reveal`，等列表条数同步后 `scroll_to_reveal_item`；
  - 未读分隔线与浏览位置仍按消息下标定位；定位未应用前不标记已读。
- 频道启动时记录 `active_has_more`，重启后「加载更早」按钮不会消失。

**BREAKING**：无。消息行功能保持不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-realtime`：消息列表虚拟滚动。

## Impact

- **客户端**：`ui/chat/messages.rs`、`app.rs`、`net/hydrate.rs`。
- **验证**：`cargo test`、client-e2e、真机 60 条频道滚动/贴底/历史按钮截图。
