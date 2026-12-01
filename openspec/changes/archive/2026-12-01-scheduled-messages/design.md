# Design

## 数据

`scheduled_messages`：

- `id`、`author_id`
- `scope_type`：`channel` / `dm` / `group`
- `scope_id`：频道、私信或群组 ID
- `content`：纯文本，1–4000 字
- `send_at`：UTC 时间
- `status`：`pending` / `sent` / `failed` / `canceled`
- `error`：失败原因
- `sent_message_id`：成功后的消息 ID

索引 `(status, send_at)` 供扫描；`author_id` 索引供列表。

## 接口

- `POST /api/v1/scheduled-messages`：`{kind, target_id, content, send_at}`，`send_at` 为 Unix 秒。
- `GET /api/v1/scheduled-messages?kind=&target_id=`：当前用户在该会话的待发送项。
- `DELETE /api/v1/scheduled-messages/{id}`：仅作者可取消 pending 项。

创建时校验：

- 会话存在且用户可访问；频道还需 `SEND_MESSAGES` 且为文字频道。
- 内容非空、≤4000 字。
- `send_at` 至少在 10 秒后、最多 30 天后。
- 单用户待发送上限 50 条。

## 投递

后台任务每 15 秒扫描 `pending` 且 `send_at <= now` 的记录，逐条：

1. 打开独立数据库会话，加载作者。
2. 按类型直接调用现有发送函数（频道 `send_message`、私信 `send_dm_message`、群组 `send_message`），使用 `client_nonce = sched-<id>` 保证重试幂等。
3. 成功标记 `sent` 并记录消息 ID；业务错误标记 `failed` 并记录原因。
4. 单条失败不影响其他任务。

复用现有发送函数意味着投递时仍会重新检查权限、自动审核、慢速模式、封禁与群成员关系；不会绕过任何现有约束。

## 客户端

- 输入框新增时钟按钮；点击打开定时弹层。
- 弹层顶部显示当前输入内容预览，提供四个相对时间预设；点击即创建并清空输入框。
- 弹层底部列出当前会话待发送项，显示相对时间与内容摘要，可取消。
- 离线/演示模式只显示弹层提示「离线状态无法定时发送」，不发请求。
- 相对时间与预设文案由 `data/schedule.rs` 统一生成，带单测。

## 取舍

- v1 只支持文本，不支持附件、语音、投票与贴纸定时。
- 不提供自定义日期时间选择器；四个预设覆盖高频场景，后续可扩展。
- 不做编辑定时消息，取消后重新创建。
