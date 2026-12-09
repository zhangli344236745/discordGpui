# Design

- `post_call_summary(db, call)` 放在 `services/calls.py`，API 与 watchdog 共用。
- 超时流程：
  1. 置 `state=ended`、`outcome=timeout`、`ended_at`；
  2. 写摘要并 flush；
  3. 推送 `CALL_END` 与 `MESSAGE_CREATE`；
  4. 提交事务。
- 摘要时长按 `created_at → ended_at` 计算，超时通常为 0 秒或响铃秒数。
- 幂等键 `call-summary:<call_id>` 不变。
- 客户端无需改动：`timeout` 已映射为「未接听」。
