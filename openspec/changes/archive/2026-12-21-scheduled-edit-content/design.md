# Design

- 服务端 `ScheduledPatch`：`content: str | None = Field(default=None, max_length=4000)`；`PATCH /scheduled-messages/{message_id}`：
  - 不存在或作者不符 → 404；
  - 状态非 pending → 409（`ApiError(409, ErrorCode.CONFLICT, "定时消息已处理", "status")`）；
  - `content = (body.content if not None else row.content).strip()`；若 content 空且 `row.attachment_ids` 空 → 400 VALIDATION_ERROR「消息不能为空」；
  - 更新 `row.content`、commit 返回 `_out(row)`。
- 客户端 `api::update_scheduled_message(message_id, content)` → `PATCH /api/v1/scheduled-messages/{id}` body `{content}`。
- 客户端状态 `schedule_editing_id: Option<String>` 与 `schedule_edit_input: Entity<InputState>`（占位「编辑定时消息内容」）。
  - 点击待发送项「编辑」：设置 editing id、回填输入、通知。
  - 「保存」：读取输入；若 `content` 为空且对应 pending 项无附件则提示「消息不能为空」；否则 PATCH，成功提示「已更新定时消息」、清空编辑态并刷新列表；失败显示错误并保留编辑态。
  - 「取消」：清空编辑态与输入。
- UI 待发送项行增加「编辑」链接 `scheduled-edit-{id}`；编辑态时在待发送区下方显示输入框与「保存/取消」（`schedule-edit-save` / `schedule-edit-cancel`）。
