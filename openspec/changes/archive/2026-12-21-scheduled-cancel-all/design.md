# Design

- 纯函数 `scheduled_cancel_summary(canceled: usize, error: Option<&str>, english: bool) -> String`：
  - 全部成功：中文 `已取消 {n} 条定时消息` / 英文 `Canceled {n} scheduled messages`。
  - 部分失败：`已取消 {n} 条，部分失败：{error}` / `Canceled {n}, some failed: {error}`。
  - 全部失败：`取消失败：{error}` / `Failed to cancel: {error}`。
- `cancel_all_scheduled_messages(cx)`：收集 `schedule_pending` 的 id；离线写提示；在线异步顺序调用 `cancel_scheduled_message`，统计成功数与首个错误，更新 `schedule_notice` 并 `load_scheduled_messages`。
- UI「待发送」行改为左右布局，存在待发送项且未加载时显示 `schedule-cancel-all`。
