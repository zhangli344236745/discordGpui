# Design

## Context

`User` 已有 `about`、`status`，`public_user` / `friend_out` / 成员列表 / 私信伙伴分别手工拼装用户字段。客户端 `MyProfile`、`Member`、`Friend` 各自保存展示数据。

## Goals / Non-Goals

**Goals：** 自定义状态可设置、可清除、跨好友与成员展示、实时更新。

**Non-Goals：** 状态表情、过期时间、活动卡片（Rich Presence）、按服务器不同状态。

## Decisions

- **存储**：`users.custom_status VARCHAR(128) DEFAULT ''`，Alembic `n1c2d3e4f5a6`。
- **接口**：`UserPatch.custom_status`，去首尾空格；空串表示清除。
- **序列化**：`UserOut`、`public_user`、`friend_out`、成员列表、私信伙伴与消息请求都返回 `custom_status`。
- **实时**：资料修改与状态修改都向好友广播 `PRESENCE_UPDATE {status, custom_status}`。
- **客户端模型**：`MyProfile.custom_status`、`Member.custom_status`；好友复用 `Friend.activity` 展示，空时回退「正在使用 GPUI Kit / 离线」。
- **设置**：账户页新增输入框；保存时 PATCH，本地先更新，失败提示。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 大量字符串复制 | 仅在资料/成员水合时创建，长度上限 128 |
| 旧快照缺字段 | serde default 空串 |
| 非好友看不到实时状态 | 成员列表在下一次结构刷新时更新，符合现状 |
| 隐私 | 状态随公开资料返回，与 Discord 行为一致 |
