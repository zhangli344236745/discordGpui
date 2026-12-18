# Design

- `subscribe_in(&reminder_custom_input, ...)`：
  - `InputEvent::Change`：若 `reminder_notice` 存在则清除并通知重绘。
  - `InputEvent::PressEnter { secondary: false, .. }`：调用 `create_custom_reminder(window, cx)`。
- `cancel_all_reminders(cx)`：取当前 `reminder_items` 全部 ID；离线时写 `reminder_notice`「离线状态无法取消提醒」；在线异步顺序执行 `DELETE /reminders/{id}`，完成后 `refresh_reminders` 并写 `automod_notice`「已取消全部提醒」。
- 提醒面板待处理标题行改为左右布局，存在待处理项时显示 `reminder-cancel-all` 按钮。
