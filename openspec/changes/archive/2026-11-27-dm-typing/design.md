# Design

## Context

频道 typing 通过 `POST /channels/{id}/typing` 向 server scope 广播；客户端用 `TYPING_START`
按当前频道过滤，并从成员列表解析显示名。私信没有对应链路。

## Goals / Non-Goals

**Goals：** 私信输入可见；不向非会话成员泄露；不影响频道 typing。

**Non-Goals：** 群组输入聚合、输入状态持久化、输入中头像动画。

## Decisions

- **接口**：`POST /dms/{dm_id}/typing` 复用 `require_dm` 与屏蔽校验，向双方 `bus.to_user`；
  事件携带 `name`，避免客户端在私信对象不在服务器成员表时显示「有人」。
- **客户端发送**：`maybe_send_typing` 按视图选择频道或私信请求；节流逻辑不变。
- **客户端接收**：同一 `TYPING_START` 分支支持两种作用域；只匹配当前频道/当前私信；
  自己的 user_id 直接忽略。
- **显示**：沿用全局 typing 状态与 4 秒过期计时。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 双方都收到自己 typing | 客户端按 `user_id` 过滤 |
| 陌生人探测会话 | `require_dm` 非成员返回 404 |
| 屏蔽关系 | 复用 `social.blocked` 校验 |
| 事件名解析 | 服务端携带 `name`，客户端优先成员表、回退事件 |
