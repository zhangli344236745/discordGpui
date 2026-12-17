# Design

- `DiscordApp` 新增 `event_delete_confirm: Option<String>`。
  - `request_event_delete(id, cx)` 只设置确认态；`cancel_event_delete(cx)` 清除；`delete_event` 入口/成功/失败均清理。
  - 关闭日程面板、切换/重置会话时清理确认态。
- `cancel_event_form(window, cx)`：复用 `reset_event_form`，额外清除 `event_notice` 并通知重绘。
- 表单底部改为横向行：提交按钮（flex_1）+「取消」按钮（id `event-form-cancel`）。
- 卡片新增确认条（`event-delete-confirm` / `event-delete-cancel`），仅在当前活动处于确认态时显示；删除图标改为调用 `request_event_delete`。
- `delete_event` 在线失败且 `error.kind == NetErrorKind::Forbidden` 时文案改为「只有活动发起人或管理员可以删除活动」。
