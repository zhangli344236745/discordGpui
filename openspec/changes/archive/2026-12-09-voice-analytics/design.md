# Design

## 数据

- `VoiceSession` 记录每次语音频道加入（不含 DM/群组通话）。
- 会话关闭点：
  - 显式 leave：记录后删除 participant 行；
  - webhook participant_left：记录后删除；
  - room_finished：为所有剩余 participant 记录后删除。
- 时长按 `left_at - joined_at` 秒；时区不一致时退回 0。

## 接口

- `MANAGE_SERVER` 权限。
- 默认 7 天，限制 1–90 天。
- 返回 totals、daily、channels；数字均为整数秒/次数。
- 不新增外部服务。

## 客户端

- 进入服务器设置「增长」页时拉取。
- 卡片显示总时长、会话、独立用户、平均时长、每日柱状与频道 Top 5。
- 7/30/90 天切换重新拉取。
- 加载失败显示提示，不影响邀请统计。

## 取舍

- 仅语音频道，不含私信/群组通话；这两类已有本地记录与通话摘要。
- 不记录每分钟峰值并发，后续可扩展。
