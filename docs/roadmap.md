# 产品路线图（Discord 对标）

> 更新日期：2026-11-30
> 目标：在现有商用基线上，按 Discord 的核心产品结构持续补齐能力。
> 执行方式：一次只推进一个 OpenSpec change；完成实现、测试、归档、更新本文件后再进入下一项。

## 推进规则

1. 每个里程碑先建 `openspec/changes/<change-name>/`（proposal / design / tasks / specs）。
2. 只做 additive 后端契约；客户端保留离线/演示回退。
3. 完成标准：pytest、ruff、cargo test、client-e2e、`openspec validate --all --strict` 全绿。
4. 归档 change、更新本文件状态、提交并重启运行中的后端与客户端。
5. 不需要用户重复说「继续」：每轮结束前从「下一项」继续；只有需要产品决策、外部密钥或不可逆操作时才暂停询问。

## 里程碑

| 顺序 | 里程碑 | Discord 对标 | OpenSpec change | 状态 |
| --- | --- | --- | --- | --- |
| M1 | 自定义状态 | Custom Status | `custom-status` | ✅ 已完成 |
| M2 | 频道慢速模式 | Slowmode | `channel-slowmode` | ✅ 已完成 |
| M3 | 消息提醒 | Remind Me | `message-reminders` | ✅ 已完成 |
| M4 | 语音音板 | Soundboard | `voice-soundboard` | ✅ 已完成 |
| M5 | 服务器发现分类 | Server Discovery | `server-discovery-tags` | ✅ 已完成 |
| M6 | 邀请增长分析 | Invite Analytics | `invite-analytics` | ✅ 已完成 |
| M7 | 多服务器首屏并发 | —（性能） | `boot-server-parallel` | ✅ 已完成 |
| M8 | 订阅计费 / Boost | Premium / Boost | 暂缓 | 暂停（需商业决策，需用户明确恢复） |
| M9 | 定时消息 | Scheduled Messages | `scheduled-messages` | ✅ 已完成 |
| M10 | 活动开始提醒 | Event Reminders | `event-start-reminders` | ✅ 已完成 |
| M11 | 活动开始通知 | Event Start Notice | `event-start-live-notification` | ✅ 已完成 |

## 里程碑说明

### M1 自定义状态（完成）

- 用户资料新增 `custom_status`，支持设置与清空。
- 好友列表、成员列表、资料卡展示；`PRESENCE_UPDATE` 实时同步。
- 后端：`users.custom_status` + `PATCH /users/@me`。
- 客户端：账户设置输入、好友/成员/资料卡展示。

### M2 频道慢速模式

- 频道设置 `slowmode_seconds`（0/5/10/30/60/300/600/3600）。
- 服务端按用户在该频道的最后一条消息执行窗口限制，返回 429 与 `retry_after`。
- 拥有 `MANAGE_MESSAGES` / `MANAGE_CHANNELS` 的用户不受限。
- 客户端频道菜单设置慢速；发送后本地倒计时并禁用输入。

### M3 消息提醒

- 对任意消息创建提醒（10 分钟 / 1 小时 / 明天）。
- 到点通过通知中心与 `NOTIFICATION_CREATE` 投递；支持查看与取消。
- 后端定时扫描到期提醒，幂等标记已发送。

### M4 语音音板

- 服务器可上传短音频（≤5 秒），成员在语音频道触发播放。
- 通过 LiveKit 数据通道广播播放指令，客户端本地混音播放。
- 服务器设置页管理音效增删与权限。

### M5 服务器发现分类

- 公开服务器支持分类标签、简介、语言与成员数排序。
- 发现页按分类/标签筛选与搜索。
- 服务端提供分页目录接口，客户端无限滚动。

### M6 邀请增长分析

- 记录邀请创建者、使用次数、加入成员与时间。
- 服务器设置新增邀请分析页：按邀请码/成员查看增长。
- 保留现有邀请创建与加入流程。

### M7 多服务器首屏并发

- `fetch_boot` 按服务器并发拉取树、成员、角色、权限与可选配置。
- 保留单服务器失败语义与既有水合顺序。

### M8 订阅计费 / Boost（暂停）

- 需要支付渠道、订阅状态、发票/退款与商业定价。
- 在用户明确恢复前不实施。

### M9 定时消息（完成）

- 频道、私信、群组支持定时文本消息。
- 后台每 15 秒扫描到期项，复用现有发送路径投递，保持权限、自动审核与广播一致。
- 客户端输入框提供四个时间预设与自定义分钟延迟，并可在弹层查看/取消待发送消息。
- 定时消息支持附带最多 10 个附件，创建前自动上传。

### M10 活动开始提醒（完成）

- 报名记录支持 15 分钟 / 1 小时 / 不提醒。
- 后台扫描在提醒窗口内投递通知，幂等标记；修改开始时间可重新提醒。
- 客户端活动卡片显示提醒档位，支持离线演示。

### M11 活动开始通知（完成）

- 活动开始后为已报名成员投递一次通知，幂等标记。
- 与「开始前不提醒」相互独立，保证开场仍可触达。
- 修改开始时间会重置开始通知标记。
