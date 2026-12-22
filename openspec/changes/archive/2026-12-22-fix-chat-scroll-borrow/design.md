# Design

- 根因：`gpui-pre` 的 `list.rs` 在 `list_state.0.borrow_mut().scroll(...)` 内调用 `scroll_handler`；处理器调用 `is_at_bottom()` → `is_scrolled_to_end()` → `borrow()` 导致 `RefCell` 重入 panic。
- 修复：纯函数 `scroll_event_at_bottom(visible_end, count, is_following_tail) -> bool`，在 `visible_range.end >= count` 或 `is_following_tail` 时认为位于底部。
- 滚动处理器仅传布尔值给 `on_message_scroll(at_bottom, cx)`，不再在回调内访问 `chat_list`；其它位置的 `is_at_bottom()` 调用不在列表借用期内，保持不变。
