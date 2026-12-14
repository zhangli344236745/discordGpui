# Design

- 时长由客户端换算成分钟提交；服务端计算 `expires_at`，上限 7 天。
- 只提交时长且已有状态时更新过期时间；提交空状态总是清除过期时间。
- 读取路径（本人资料、好友、成员、私信）统一用 `active_custom_status` 屏蔽过期文本。
- `status_expiry` 每 30 秒扫描：清空文本与过期时间，user scope 推 `CUSTOM_STATUS_CLEARED`，好友 scope 推空 `PRESENCE_UPDATE`。
- SQLite 读回的时间可能不带时区，比较前统一补 UTC。
- 客户端 `custom_status_duration` 为 `None` 时保存保留当前过期时间；客户端本地先展示「已设置自动清除」，以服务端返回为准。
