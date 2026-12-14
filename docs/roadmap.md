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
| M12 | 活动签到 | Event Check-in | `event-checkin` | ✅ 已完成 |
| M13 | 活动出席导出 | Attendance Export | `event-attendance-export` | ✅ 已完成 |
| M14 | 活动结束回顾 | Event Recap | `event-recap-notification` | ✅ 已完成 |
| M15 | 活动日历订阅 | Event iCal Feed | `event-calendar-feed` | ✅ 已完成 |
| M16 | 活动订阅撤销 | Revoke Event Feed | `event-calendar-revoke` | ✅ 已完成 |
| M17 | 活动订阅状态 | Event Feed Status | `event-feed-status` | ✅ 已完成 |
| M18 | 新成员加入通知 | Join Notifications | `server-join-notify` | ✅ 已完成 |
| M19 | 活动个人筛选 | My Events | `event-personal-filters` | ✅ 已完成 |
| M20 | 活动搜索 | Event Search | `event-search` | ✅ 已完成 |
| M21 | 入群欢迎消息 | Welcome Message | `server-welcome-message` | ✅ 已完成 |
| M22 | 欢迎语模板 | Welcome Template | `welcome-template-custom` | ✅ 已完成 |
| M23 | 欢迎语预览 | Template Preview | `welcome-template-preview` | ✅ 已完成 |
| M24 | 成员增长统计 | Member Growth | `member-growth-analytics` | ✅ 已完成 |
| M25 | 成员增长导出 | Growth CSV | `member-growth-export` | ✅ 已完成 |
| M26 | 成员增长钻取 | Growth Drilldown | `member-growth-source-drilldown` | ✅ 已完成 |
| M27 | 活动通知类型 | Event Notification | `event-notification-kind` | ✅ 已完成 |
| M28 | 成员名单导出 | Members CSV | `members-export` | ✅ 已完成 |
| M29 | 成员最近加入排序 | Recent Members | `member-sort-recent` | ✅ 已完成 |
| M30 | 成员加入元数据 | Join Metadata | `member-join-metadata` | ✅ 已完成 |
| M31 | 成员加入时长筛选 | Tenure Filters | `member-tenure-filters` | ✅ 已完成 |
| M32 | 客户端零告警清理 | Warning Cleanup | `client-warning-cleanup` | ✅ 已完成 |
| M33 | CI 零告警门禁 | Warning Gate | `ci-warning-gate` | ✅ 已完成 |
| M34 | 入群自动角色 | Auto Join Roles | `server-join-roles` | ✅ 已完成 |
| M35 | 入群设置预览 | Join Preview | `join-flow-summary` | ✅ 已完成 |
| M36 | 成员自我角色 | Self Roles | `server-self-roles` | ✅ 已完成 |
| M37 | 自我角色审计 | Self Role Audit | `self-role-audit` | ✅ 已完成 |
| M38 | 审计日志搜索 | Audit Search | `audit-search` | ✅ 已完成 |
| M39 | 审计真实时间 | Audit Timestamps | `audit-real-time` | ✅ 已完成 |
| M40 | 审计时间筛选 | Audit Time Range | `audit-time-range` | ✅ 已完成 |
| M41 | 审计分页加载 | Audit Pagination | `audit-pagination` | ✅ 已完成 |
| M42 | 审计按成员筛选 | Audit Actor Filter | `audit-actor-filter` | ✅ 已完成 |
| M43 | 审计按时间清理 | Audit Retention | `audit-retention-cleanup` | ✅ 已完成 |
| M44 | 资料卡加入时间 | Join Time | `profile-join-time` | ✅ 已完成 |
| M45 | 资料卡复制 ID | Copy ID | `profile-copy-id` | ✅ 已完成 |
| M46 | 资料卡全部角色 | All Roles | `profile-all-roles` | ✅ 已完成 |
| M47 | 资料卡角色样式 | Role Styles | `profile-role-styles` | ✅ 已完成 |
| M48 | 资料卡角色钻取 | Role Drilldown | `profile-role-drilldown` | ✅ 已完成 |
| M49 | 服务器图标上传 | Server Icon | `server-icon-upload` | ✅ 已完成 |
| M50 | 发现页服务器图标 | Discover Icons | `discover-server-icons` | ✅ 已完成 |
| M51 | 统一服务器图标组件 | Icon Component | `server-icon-component` | ✅ 已完成 |
| M52 | 论坛标签筛选 | Forum Tags | `forum-tag-filter` | ✅ 已完成 |
| M53 | 通话/语音记录导出 | History CSV | `history-csv-export` | ✅ 已完成 |
| M54 | 通话记录时间筛选 | Call Range | `call-history-range` | ✅ 已完成 |
| M55 | 语音记录时间筛选 | Voice Range | `voice-history-range` | ✅ 已完成 |
| M56 | 通话记录搜索 | Call Search | `call-history-search` | ✅ 已完成 |
| M57 | 语音记录范围 | Voice Scope | `voice-history-scope` | ✅ 已完成 |
| M58 | 语音记录搜索 | Voice Search | `voice-history-search` | ✅ 已完成 |
| M59 | 服务器设置搜索 | Settings Search | `server-settings-search` | ✅ 已完成 |
| M60 | 用户设置搜索 | User Settings Search | `user-settings-search` | ✅ 已完成 |
| M61 | 设置最近访问 | Recent Sections | `settings-recent-sections` | ✅ 已完成 |
| M62 | 设置最近访问持久化 | Recent Persist | `settings-recent-persist` | ✅ 已完成 |
| M63 | 服务器横幅上传 | Server Banner | `server-banner-upload` | ✅ 已完成 |
| M64 | 邀请弹层横幅 | Invite Banner | `invite-banner` | ✅ 已完成 |
| M65 | 欢迎屏幕横幅 | Welcome Banner | `welcome-banner` | ✅ 已完成 |
| M66 | 书签 CSV 导出 | Bookmarks CSV | `bookmarks-csv-export` | ✅ 已完成 |
| M67 | 书签来源/时间筛选 | Bookmarks Filter | `bookmarks-filter` | ✅ 已完成 |
| M68 | 书签按作者筛选 | Bookmarks Author | `bookmarks-author-filter` | ✅ 已完成 |
| M69 | 目标平台验收工具 | Platform Smoke | `platform-verification-kit` | ✅ 已完成 |
| M70 | 审计动作拆分 | Audit Action | `audit-action-split` | ✅ 已完成 |
| M71 | 审计目标记录 | Audit Target | `audit-target-recording` | ✅ 已完成 |
| M72 | 审计目标筛选 | Audit Target Filter | `audit-target-filter` | ✅ 已完成 |
| M73 | 审计目标跳转 | Audit Target Jump | `audit-target-jump` | ✅ 已完成 |
| M74 | 频道审计目标 | Channel Targets | `audit-channel-targets` | ✅ 已完成 |
| M75 | 发现页服务器收藏 | Discover Favorites | `discover-favorites` | ✅ 已完成 |
| M76 | 收藏跨设备同步 | Favorites Sync | `discover-favorites-sync` | ✅ 已完成 |
| M77 | 翻译目标语言 | Translation Target | `translation-target-language` | ✅ 已完成 |
| M78 | 翻译目标同步 | Translation Sync | `translation-target-sync` | ✅ 已完成 |
| M79 | 自动中英翻译 | Auto Translate | `translation-auto-target` | ✅ 已完成 |
| M80 | 翻译隐藏原文 | Hide Original | `translation-hide-original` | ✅ 已完成 |
| M81 | 隐藏原文同步 | Hide Sync | `translation-hide-sync` | ✅ 已完成 |
| M82 | 翻译偏好重置 | Translation Reset | `translation-reset` | ✅ 已完成 |
| M83 | 服务器文件夹 | Server Folders | `server-folders` | ✅ 已完成 |
| M84 | 文件夹与成员排序 | Folder Order | `server-folder-order` | ✅ 已完成 |
| M85 | 菜单文件夹快捷切换 | Menu Folder Switch | `server-menu-folders` | ✅ 已完成 |
| M86 | 服务器栏未读角标 | Rail Unread Badges | `server-rail-unread` | ✅ 已完成 |
| M87 | 文件夹多端实时同步 | Folder Realtime Sync | `server-folders-realtime` | ✅ 已完成 |
| M88 | 好友备注 | Friend Notes | `friend-notes` | ✅ 已完成 |
| M89 | 服务器栏拖拽 | Rail Drag & Drop | `server-rail-drag` | ✅ 已完成 |
| M90 | 文件夹颜色 | Folder Colors | `server-folder-colors` | ✅ 已完成 |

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

### M12 活动签到（完成）

- 已报名成员可在活动进行中签到/取消签到。
- 活动卡片展示签到人数；取消报名会删除签到记录。
- 签到接口幂等，未报名返回 400。

### M13 活动出席导出（完成）

- 报名列表返回签到状态与签到时间。
- 活动卡片可导出 CSV，包含用户、签到状态、签到时间与报名时间。
- 离线演示活动不提供导出入口。

### M14 活动结束回顾（完成）

- 活动结束后向报名成员投递一次回顾通知。
- 回顾包含报名人数与签到人数，幂等标记。
- 修改开始时间会重置回顾标记。

### M15 活动日历订阅（完成）

- 服务器可生成/撤销只读活动 iCal 链接。
- Feed 输出未来 180 天活动，含标题、描述、频道地点与时间。
- 活动面板一键生成并复制订阅链接。

### M16 活动订阅撤销（完成）

- 活动面板新增「撤销订阅」，调用既有删除接口。
- 撤销后旧链接立即 404；离线模式给出提示。

### M17 活动订阅状态（完成）

- 新增订阅状态接口，返回是否开启与生成时间。
- 活动面板显示「订阅已开启 · 日期」，生成/撤销后自动刷新。

### M18 新成员加入通知（完成）

- 服务器所有者可开启/关闭新成员加入通知。
- 通过邀请或发现页加入时，向所有者发送含成员名与来源的通知。
- 通知目标为服务器第一个频道。

### M19 活动个人筛选（完成）

- 活动面板新增「我报名的」「我签到的」筛选与实时计数。
- 筛选标签接入英文翻译；离线演示同样生效。

### M20 活动搜索（完成）

- 活动面板新增搜索框，匹配标题、描述、频道与发起人。
- 搜索与状态/个人筛选叠加，无结果有专用空状态。

### M21 入群欢迎消息（完成）

- 服务器可配置入群欢迎文字频道。
- 邀请/发现页加入时由系统机器人发送欢迎消息并实时广播。
- 概览页可选择关闭或前 6 个文字频道。

### M22 欢迎语模板（完成）

- 欢迎语支持 `{user}` 与 `{server}` 占位符，空模板使用默认文案。
- 概览页提供模板输入与保存；失败回滚。

### M23 欢迎语预览（完成）

- 模板输入框下方即时预览最终欢迎语。
- 支持 `{user}`/`{server}` 替换与空模板默认文案。

### M24 成员增长统计（完成）

- 记录成员加入/离开事件与加入来源。
- 增长页新增成员增长卡片：加入、离开、净增、每日趋势与来源排行。
- 支持 7/30/90 天切换。

### M25 成员增长导出（完成）

- 成员增长卡片支持导出 CSV。
- 导出含总计、每日趋势与来源排行。

### M26 成员增长钻取（完成）

- 成员增长支持按加入来源筛选。
- 点击来源行钻取，显示可清除的筛选 Chip；导出跟随筛选。

### M27 活动通知类型（完成）

- 活动提醒/开始/回顾使用独立 `event` 类型。
- 收件箱新增「活动」筛选与日历图标，类型标签接入英文。

### M28 成员名单导出（完成）

- 成员页支持导出当前筛选结果 CSV。
- 含身份名、展示名、昵称、角色、在线、禁言原因与加入分钟。

### M29 成员最近加入排序（完成）

- 成员条目记录加入顺序，成员页支持「默认排序 / 最近加入」切换。
- 排序在搜索与角色筛选结果上生效。

### M30 成员加入元数据（完成）

- 成员接口返回加入顺序与加入分钟数。
- 客户端显示真实加入时间，最近加入排序使用服务端顺序。

### M31 成员加入时长筛选（完成）

- 成员页新增「新成员（7 天）」「老成员（30 天）」筛选。
- 筛选与搜索、排序、CSV 导出叠加。

### M32 客户端零告警清理（完成）

- 默认 `cargo check` 零告警。
- 删除未读字段与重复函数，特性专用函数按条件允许。
- 修正原生屏幕音频 `@available` 写法；仅剩第三方 libwebrtc 链接器告警。

### M33 CI 零告警门禁（完成）

- 新增 `scripts/check-warnings.sh`，检查普通构建与测试目标。
- macOS 客户端 CI 在 Check 后执行零告警检查。

### M34 入群自动角色（完成）

- 服务器可配置最多 10 个入群自动角色。
- 邀请/发现页加入时自动分配；概览页支持多选。

### M35 入群设置预览（完成）

- 概览页展示自动角色、欢迎频道与所有者通知的组合摘要。
- 未配置项显示「未配置」，支持中英文。

### M36 成员自我角色（完成）

- 管理员可开放最多 10 个可自我分配角色。
- 成员在服务器菜单领取/取消；接口幂等并校验开放列表。

### M37 自我角色审计（完成）

- 领取/取消自我角色写入审计日志，含角色名。
- 幂等请求不产生重复审计。

### M38 审计日志搜索（完成）

- 审计页支持按操作者、动作与详情搜索。
- 搜索与类别筛选叠加，导出跟随结果。

### M39 审计真实时间（完成）

- 审计日志显示服务端真实 `MM-DD HH:MM`，本地演示回退相对时间。
- CSV 导出新增时间列。

### M40 审计时间筛选（完成）

- 审计页新增 24 小时 / 7 天 / 30 天筛选。
- 与类别、搜索叠加，导出跟随结果。

### M41 审计分页加载（完成）

- 审计条目保存服务端 ID，支持 `before` 游标加载更早日志。
- 加载后前插、去重并更新 has_more；清空后隐藏入口。

### M42 审计按成员筛选（完成）

- 点击日志操作者按成员筛选，支持 Chip 清除。
- 与类别、时间、关键词叠加；切换服务器清理。

### M43 审计按时间清理（完成）

- 支持只清理指定天数之前的审计日志，并记录清理审计。
- 审计页新增「清理 30 天前」；离线按分钟数本地清理。

### M44 资料卡加入时间（完成）

- 成员资料卡显示真实加入时长，支持中英文。
- 非成员资料不显示该行。

### M45 资料卡复制 ID（完成）

- 资料卡显示「复制 ID」，从成员/人员索引解析用户 ID。
- 无 ID 时隐藏，支持中英文。

### M46 资料卡全部角色（完成）

- 成员模型保存全部角色名，资料卡以 Chip 展示。
- 无角色回退「成员」，旧快照兼容。

### M47 资料卡角色样式（完成）

- 角色 Chip 使用角色颜色与图标。
- 未定义角色回退默认样式。

### M48 资料卡角色钻取（完成）

- 点击资料卡角色 Chip 直达成员页并应用角色筛选。
- 自动关闭资料卡、切换到服务器视图。

### M49 服务器图标上传（完成）

- 管理员可上传/移除服务器图标，服务器栏与概览预览渲染图片。
- 空图标回退首字符徽标；上传复用附件存储与图片缓存。

### M50 发现页服务器图标（完成）

- 发现页网格、推荐与详情统一渲染上传图标。
- 加载中/无图时显示徽标占位。

### M51 统一服务器图标组件（完成）

- 新增 `ui::server_icon`，统一图片/徽标、圆角、裁切与占位。
- 服务器栏、设置、发现页与服务器菜单全部复用。

### M52 论坛标签筛选（完成）

- 论坛列表新增标签筛选行，与搜索、排序叠加。
- 标签来自当前频道帖子去重，支持「全部」清除。

### M53 通话/语音记录导出（完成）

- 通话记录与语音记录面板新增 CSV 导出。
- 成功/失败在面板内提示，空数据给出说明。

### M54 通话记录时间筛选（完成）

- 通话记录新增今天 / 7 天 / 30 天筛选。
- 导出跟随当前时间范围。

### M55 语音记录时间筛选（完成）

- 语音记录新增今天 / 7 天 / 30 天筛选。
- 进行中记录不受筛选影响，导出跟随范围。

### M56 通话记录搜索（完成）

- 通话记录支持按好友/群组名称搜索。
- 与时间范围叠加，导出跟随搜索结果。

### M57 语音记录范围（完成）

- 语音记录支持「当前频道 / 全部频道」切换。
- 全部频道按时间倒序，与时间筛选叠加，导出跟随范围。

### M58 语音记录搜索（完成）

- 语音记录支持按服务器/频道名称搜索。
- 与范围、时间筛选叠加，导出跟随结果。

### M59 服务器设置搜索（完成）

- 服务器设置侧栏新增分类搜索，支持中英文名。
- 无匹配提示，清空恢复全部。

### M60 用户设置搜索（完成）

- 用户设置侧栏新增分类搜索，按当前语言分类名过滤。
- 非管理员分类仍隐藏，无匹配提示。

### M61 设置最近访问（完成）

- 用户/服务器设置记录最近访问的 4 个分类并置顶展示。
- 去重、最新在前，点击直接跳转。

### M62 设置最近访问持久化（完成）

- 最近访问分类写入客户端快照，重启后恢复并截断为 4 个。
- 旧快照缺字段默认空。

### M63 服务器横幅上传（完成）

- 管理员可上传/移除服务器横幅，概览页预览。
- 发现页服务器详情顶部展示横幅。

### M64 邀请弹层横幅（完成）

- 邀请弹层标题下展示服务器横幅。
- 通用对话框支持可选横幅，无横幅不占位。

### M65 欢迎屏幕横幅（完成）

- 欢迎屏幕顶部展示服务器横幅，头部使用统一图标组件。
- 无图时保持原占位布局。

### M66 书签 CSV 导出（完成）

- 书签面板支持导出当前搜索结果的 CSV。
- 含来源、作者、正文、保存时长与消息时间。

### M67 书签来源/时间筛选（完成）

- 书签支持频道/私信与 7/30 天筛选。
- 与搜索叠加，导出跟随结果。

### M68 书签按作者筛选（完成）

- 点击书签作者按作者筛选，支持 Chip 清除。
- 与搜索、来源、时间叠加，导出跟随结果。

### M69 目标平台验收工具（完成）

- 新增 Windows/Linux 冒烟脚本与实机验收清单。
- 覆盖产物、媒体依赖、配置目录、后端健康与人工音视频/更新检查。

### M70 审计动作拆分（完成）

- 服务端 detail 按 ` / ` 拆为动作与补充内容。
- 审计页不再统一显示「操作」，搜索可匹配动作。

### M71 审计目标记录（完成）

- 角色/成员关键操作写入审计 target。
- 客户端保存 target 并纳入搜索。

### M72 审计目标筛选（完成）

- 审计行展示角色/成员/频道目标名称，点击按目标筛选。
- 与类别、成员、时间、搜索叠加，导出跟随筛选。

### M73 审计目标跳转（完成）

- 审计目标新增「打开」，可跳转角色、成员搜索或频道。
- 无法解析时回退为目标筛选。

### M74 频道审计目标（完成）

- 分类与频道创建/更新/删除写入 target。
- 客户端目标解析、筛选与频道跳转自动复用。

### M75 发现页服务器收藏（完成）

- 服务器卡片支持星标收藏，分类行新增「收藏」筛选。
- 收藏写入客户端快照，重启恢复。

### M76 收藏跨设备同步（完成）

- 新增用户收藏表与 `/users/@me/discover-favorites` 接口。
- 在线同步、失败回滚，离线保留本地快照。

### M77 翻译目标语言（完成）

- 语言设置新增翻译目标语言选择，支持跟随界面与 8 种常用语言。
- 目标写入偏好，翻译请求与导出生效。

### M78 翻译目标同步（完成）

- 服务端保存翻译目标语言，语言设置页拉取并同步。
- 失败保留本地值并提示。

### M79 自动中英翻译（完成）

- 翻译目标新增「自动（中↔英）」。
- 含中文消息译成英文，其它消息译成中文。

### M80 翻译隐藏原文（完成）

- 新增「翻译时隐藏原文」开关，已翻译消息可只显示译文。
- 未翻译消息始终显示原文，偏好持久化。

### M81 隐藏原文同步（完成）

- 隐藏原文开关写入用户设置并跨设备同步。
- 与翻译目标可独立更新，失败保留本地。

### M82 翻译偏好重置（完成）

- 语言设置新增一键重置翻译目标与隐藏原文。
- 在线同步服务端，失败提示但保留本地默认。

### M83 服务器文件夹（完成）

- 新增服务器文件夹表与列表/新建/修改/删除接口，服务器只属于一个文件夹。
- 服务器栏按文件夹分组并可折叠，设置页支持新建、重命名、删除与成员切换。
- 文件夹与折叠状态跨设备同步，离线保留本地快照。

### M84 文件夹与成员排序（完成）

- 新增文件夹整体排序接口，设置页支持文件夹上移/下移。
- 文件夹内服务器支持上移/下移/移出并同步 `server_ids` 顺序。
- 服务器栏按保存顺序展示文件夹与成员，失败回滚。

### M85 菜单文件夹快捷切换（完成）

- 服务器菜单新增文件夹快捷区，当前归属高亮。
- 一键移动或移出文件夹，空状态提示创建入口。
- 同步失败在菜单内提示并回滚。

### M86 服务器栏未读角标（完成）

- 服务器图标显示未读总数，静音服务器使用灰色角标。
- 收起文件夹显示成员未读聚合，展开后由成员各自展示。
- 未读数随频道已读与实时事件自动更新。

### M87 文件夹多端实时同步（完成）

- 新增 `SERVER_FOLDERS_UPDATE` 用户级 Gateway 事件。
- 新建、修改、排序、删除文件夹后推送，客户端即时重新拉取。
- 多端无需重启即可看到文件夹变化。

### M88 好友备注（完成）

- 新增好友私有备注表与查询/保存/清除接口，仅好友可设置。
- 资料卡展示备注并支持编辑，留空即清除，离线写入本地快照。
- 备注变更通过 `FRIEND_NOTE_UPDATE` 多端同步。

### M89 服务器栏拖拽（完成）

- 拖拽文件夹卡片可调整文件夹顺序，拖拽服务器图标可移入文件夹。
- 透明拖影不遮挡布局，点击切换与折叠行为保持不变。
- 拖入沿用互斥逻辑，排序/归组失败回滚并提示。

### M90 文件夹颜色（完成）

- 文件夹新增颜色字段与色板选择，默认 #5865F2，硬同步到服务端。
- 服务器栏标题胶囊与卡片边框使用文件夹颜色，选中时边框用强调色。
- 颜色失败回滚并提示，旧快照自动回退默认色。















































































