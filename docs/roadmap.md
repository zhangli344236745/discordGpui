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
| M91 | 自定义状态过期 | Status Expiry | `status-expiry` | ✅ 已完成 |
| M92 | 成员审核备注 | Member Notes | `member-notes` | ✅ 已完成 |
| M93 | CI 质量门禁 | CI Quality Gates | `ci-quality-gates` | ✅ 已完成 |
| M94 | 审核备注搜索导出 | Member Notes Tools | `member-notes-tools` | ✅ 已完成 |
| M95 | 频道收藏 | Channel Favorites | `channel-favorites` | ✅ 已完成 |
| M96 | 共享控件英文文案 | Shared UI i18n | `ui-helper-i18n` | ✅ 已完成 |
| M97 | 状态自定义清除分钟 | Custom Status Minutes | `status-custom-minutes` | ✅ 已完成 |
| M98 | 审核备注过滤 | Member Note Filters | `member-notes-filters` | ✅ 已完成 |
| M99 | 设置页英文补齐 | Settings i18n Sweep | `settings-i18n-sweep` | ✅ 已完成 |
| M100 | 收藏频道排序 | Favorite Order | `channel-favorite-order` | ✅ 已完成 |
| M101 | 服务器模板分享 | Server Templates | `server-templates` | ✅ 已完成 |
| M102 | 模板结构预览 | Template Preview | `template-preview` | ✅ 已完成 |
| M103 | 设置搜索关键词 | Settings Search | `settings-search-keywords` | ✅ 已完成 |
| M104 | 资料卡共同关系 | Profile Mutuals | `profile-mutual` | ✅ 已完成 |
| M105 | 共同关系跳转 | Mutual Links | `profile-mutual-links` | ✅ 已完成 |
| M106 | 模板公开目录 | Template Discovery | `template-discovery` | ✅ 已完成 |
| M107 | 探索页模板目录 | Template Directory | `template-directory-page` | ✅ 已完成 |
| M108 | 模板详情弹层 | Template Detail | `template-detail-modal` | ✅ 已完成 |
| M109 | 模板应用到服务器 | Template Apply | `template-apply` | ✅ 已完成 |
| M110 | 模板举报与下架 | Template Reports | `template-reports` | ✅ 已完成 |
| M111 | 模板审核管理页 | Template Review UI | `template-review-ui` | ✅ 已完成 |
| M112 | 加入审批 | Join Approval | `join-approval` | ✅ 已完成 |
| M113 | 加入申请通知跳转 | Join Request Notifications | `join-request-notifications` | ✅ 已完成 |
| M114 | 邀请加入审批 | Invite Join Approval | `invite-join-approval` | ✅ 已完成 |
| M115 | 加入申请角标 | Join Request Badge | `join-request-badge` | ✅ 已完成 |
| M116 | 拒绝理由与申请冷却 | Reject Reason & Cooldown | `join-reject-cooldown` | ✅ 已完成 |
| M117 | 译文逐条查看原文 | Reveal Original | `translation-reveal` | ✅ 已完成 |
| M118 | 概览加入申请入口 | Overview Join Requests | `overview-join-requests` | ✅ 已完成 |
| M119 | 批量展开收起原文 | Reveal All | `translation-reveal-all` | ✅ 已完成 |
| M120 | 审核备注批量导出 | Member Notes Batch | `member-notes-batch` | ✅ 已完成 |
| M121 | 模板使用统计 | Template Usage Stats | `template-usage-stats` | ✅ 已完成 |
| M122 | 模板统计明细 | Template Stats Detail | `template-stats-detail` | ✅ 已完成 |
| M123 | 模板每日趋势 | Template Stats Daily | `template-stats-daily` | ✅ 已完成 |
| M124 | 清理旧审核备注 | Prune Old Notes | `member-notes-prune` | ✅ 已完成 |
| M125 | 批量处理加入申请 | Join Requests Batch | `join-requests-batch` | ✅ 已完成 |
| M126 | 加入申请分页加载 | Join Requests Pagination | `join-requests-pagination` | ✅ 已完成 |
| M127 | 加入申请状态筛选 | Join Requests Filter | `join-requests-status-filter` | ✅ 已完成 |
| M128 | 入群问题 | Join Question | `join-question` | ✅ 已完成 |
| M129 | 模板目录排序与趋势标签 | Template Sort & Trend Label | `template-directory-sort` | ✅ 已完成 |
| M130 | 多个入群问题 | Multi Join Questions | `multi-join-questions` | ✅ 已完成 |
| M131 | 审核备注归档与恢复 | Member Notes Archive | `member-notes-archive` | ✅ 已完成 |
| M132 | 语音 Deafen 真实静音与同步 | Voice Deafen Sync | `voice-deafen-sync` | ✅ 已完成 |
| M133 | 语音治理权限与服务器 Deafen | Voice Governance | `voice-governance-permissions` | ✅ 已完成 |
| M134 | 移动语音成员 | Move Members | `voice-move-members` | ✅ 已完成 |
| M135 | 服务器静音强制状态 | Server Mute | `voice-server-mute` | ✅ 已完成 |
| M136 | 语音频道人数上限 | Voice User Limit | `voice-user-limit` | ✅ 已完成 |
| M137 | 语音频道状态 | Voice Channel Status | `voice-channel-status` | ✅ 已完成 |
| M138 | Stage 发言权限与主持管理 | Stage Speak & Host | `stage-speak-permission` | ✅ 已完成 |
| M139 | 语音治理角色层级 | Voice Moderation Hierarchy | `voice-moderation-hierarchy` | ✅ 已完成 |
| M140 | 语音播放音量与音板静音 | Audio Playback Volume | `voice-audio-volume` | ✅ 已完成 |
| M141 | 音板播放权限与服务端校验 | Soundboard Permission | `soundboard-permission` | ✅ 已完成 |
| M142 | 语音设备偏好持久化 | Voice Device Persistence | `voice-device-persistence` | ✅ 已完成 |
| M143 | 输入音量与本地预览音量 | Input Gain & Preview Volume | `voice-input-gain` | ✅ 已完成 |
| M144 | 输入灵敏度与语音活动检测 | Input Sensitivity & VAD | `voice-input-sensitivity` | ✅ 已完成 |
| M145 | 活动频道联动与一键加入 | Event Channel Join | `event-channel-join` | ✅ 已完成 |
| M146 | 活动通知本地提醒与点击直达 | Event Notification Jump | `event-notifications-join` | ✅ 已完成 |
| M147 | 活动落地频道真实选择 | Event Channel Picker | `event-channel-picker` | ✅ 已完成 |
| M148 | 活动编辑与我发起的筛选 | Event Edit & Hosted Filter | `event-edit-hosted` | ✅ 已完成 |
| M149 | 活动表单取消与删除确认 | Event Form Polish | `event-form-polish` | ✅ 已完成 |
| M150 | 活动批量管理与导出 | Event Batch Actions | `event-batch-actions` | ✅ 已完成 |
| M151 | 按键说话按键可配置 | Push-to-Talk Keybinding | `voice-ptt-keybinding` | ✅ 已完成 |
| M152 | 语音频道快捷邀请好友 | Voice Invite Friend | `voice-invite-friend` | ✅ 已完成 |
| M153 | 按键说话松手延迟 | PTT Release Delay | `voice-ptt-release-delay` | ✅ 已完成 |
| M154 | 语音邀请面板好友搜索 | Voice Invite Search | `voice-invite-search` | ✅ 已完成 |
| M155 | 本地活动提醒系统通知与深链 | Local Event Desktop Notify | `event-local-desktop-notify` | ✅ 已完成 |
| M156 | 语音邀请面板最近邀请记录 | Voice Recent Invites | `voice-invite-recent` | ✅ 已完成 |
| M157 | 按键说话按键录制监听 | PTT Key Capture | `voice-ptt-key-capture` | ✅ 已完成 |
| M158 | 语音邀请排除已在频道好友 | Voice Invite In-Channel | `voice-invite-in-channel` | ✅ 已完成 |
| M159 | 按键说话修饰键组合 | PTT Modifier Binding | `voice-ptt-modifier-binding` | ✅ 已完成 |
| M160 | 活动个人提醒预设扩展 | Event Reminder Presets | `event-reminder-presets` | ✅ 已完成 |
| M161 | 语音邀请发送状态展示 | Voice Invite Status | `voice-invite-status` | ✅ 已完成 |
| M162 | 活动提醒自定义分钟数 | Event Reminder Custom | `event-reminder-custom` | ✅ 已完成 |
| M163 | 语音邀请一键邀请全部在线好友 | Voice Invite Batch | `voice-invite-batch` | ✅ 已完成 |
| M164 | 音板面板音效搜索 | Soundboard Search | `voice-soundboard-search` | ✅ 已完成 |
| M165 | 音板收藏与最近播放 | Soundboard Favorites & Recent | `voice-soundboard-favorites` | ✅ 已完成 |
| M166 | 音板仅看收藏筛选 | Soundboard Favorites Filter | `voice-soundboard-favorites-filter` | ✅ 已完成 |
| M167 | 消息提醒预设扩展与自定义分钟 | Message Reminder Presets | `message-reminder-presets` | ✅ 已完成 |
| M168 | 语音邀请仅看在线筛选 | Voice Invite Online Filter | `voice-invite-online-filter` | ✅ 已完成 |
| M169 | 消息提醒回车提交与全部取消 | Message Reminder UX | `message-reminder-ux` | ✅ 已完成 |
| M170 | 语音邀请汇总与最近记录清空 | Voice Invite Summary | `voice-invite-summary` | ✅ 已完成 |
| M171 | 图片附件自动预览开关 | Attachment Auto Preview | `attachment-auto-preview-toggle` | ✅ 已完成 |
| M172 | 消息提醒通知直达原消息 | Reminder Message Jump | `reminder-message-jump` | ✅ 已完成 |
| M173 | 日程面板英文动态文案 | Event Panel i18n | `event-i18n-polish` | ✅ 已完成 |
| M174 | 日程活动分类筛选 | Event Category Filter | `event-category-filter` | ✅ 已完成 |
| M175 | 活动信息复制分享与双语时间 | Event Copy Summary | `event-copy-summary` | ✅ 已完成 |
| M176 | 通话记录结果筛选 | Call History Outcome Filter | `call-history-outcome-filter` | ✅ 已完成 |
| M177 | 历史记录清空二次确认 | History Clear Confirm | `history-clear-confirm` | ✅ 已完成 |
| M178 | 语音记录排序切换 | Voice History Sort | `voice-history-sort` | ✅ 已完成 |
| M179 | 通话记录排序切换 | Call History Sort | `call-history-sort` | ✅ 已完成 |
| M180 | 图片缓存统计与清空 | Image Cache Settings | `image-cache-settings` | ✅ 已完成 |
| M181 | 定时消息全部取消 | Scheduled Cancel All | `scheduled-cancel-all` | ✅ 已完成 |
| M182 | 收件箱提醒筛选 | Notification Reminder Filter | `notification-reminder-filter` | ✅ 已完成 |
| M183 | 搜索中心最近搜索 | Recent Searches | `search-recent` | ✅ 已完成 |
| M184 | 活动复制为草稿 | Event Duplicate | `event-duplicate` | ✅ 已完成 |
| M185 | 定时消息待发送摘要 | Scheduled Preview | `scheduled-preview` | ✅ 已完成 |
| M186 | 设置页本地静音成员管理 | Local Mute Settings | `voice-local-mute-settings` | ✅ 已完成 |
| M187 | 音板收藏清空 | Soundboard Clear Favorites | `soundboard-favorites-clear` | ✅ 已完成 |
| M188 | 音板最近播放清空 | Soundboard Clear Recent | `soundboard-recent-clear` | ✅ 已完成 |
| M189 | 搜索中心快捷筛选 | Search Quick Filters | `search-quick-filters` | ✅ 已完成 |
| M190 | 设置页管理已静音通知来源 | Notification Mute Settings | `notification-mute-settings` | ✅ 已完成 |
| M191 | 语音房间参与者搜索 | Voice Participant Search | `voice-participant-search` | ✅ 已完成 |
| M192 | 编辑待发送定时消息正文 | Scheduled Edit Content | `scheduled-edit-content` | ✅ 已完成 |
| M193 | 调整待发送定时消息发送时间 | Scheduled Reschedule | `scheduled-reschedule` | ✅ 已完成 |
| M194 | 搜索清除全部过滤条件 | Search Clear Filters | `search-clear-filters` | ✅ 已完成 |
| M195 | 好友页搜索 | Friends Search | `friends-search` | ✅ 已完成 |
| M196 | 语音邀请附言 | Voice Invite Note | `voice-invite-note` | ✅ 已完成 |
| M197 | 最近邀请单条移除 | Recent Invite Remove | `voice-invite-recent-remove` | ✅ 已完成 |
| M198 | 最近搜索单条移除 | Recent Search Remove | `search-recent-remove` | ✅ 已完成 |
| M199 | 消息请求搜索 | Message Requests Search | `message-requests-search` | ✅ 已完成 |
| M200 | 音板收藏与最近播放单条移除 | Soundboard Item Remove | `soundboard-item-remove` | ✅ 已完成 |
| M201 | 待发送定时消息搜索 | Scheduled Messages Search | `scheduled-messages-search` | ✅ 已完成 |
| M202 | 置顶消息搜索 | Pinned Messages Search | `pinned-messages-search` | ✅ 已完成 |
| M203 | 语音与通话历史单条移除 | History Item Remove | `history-item-remove` | ✅ 已完成 |
| M204 | 开发者应用搜索 | Dev Apps Search | `dev-apps-search` | ✅ 已完成 |
| M205 | 待审服务器搜索 | Server Review Search | `server-review-search` | ✅ 已完成 |
| M206 | 邀请链接列表搜索 | Invite List Search | `invite-list-search` | ✅ 已完成 |
| M207 | 服务器表情与命令搜索 | Server Content Search | `server-content-search` | ✅ 已完成 |
| M208 | 举报列表搜索 | Reports Search | `reports-search` | ✅ 已完成 |
| M209 | 修复聊天滚动回调列表借用崩溃 | Fix Chat Scroll Borrow | `fix-chat-scroll-borrow` | ✅ 已完成 |
| M210 | 自动审核规则搜索 | AutoMod Search | `automod-search` | ✅ 已完成 |
| M211 | 加入申请搜索 | Join Requests Search | `join-requests-search` | ✅ 已完成 |
| M212 | 我的工单搜索 | Support Ticket Search | `support-ticket-search` | ✅ 已完成 |
| M213 | 已登录设备搜索 | Security Sessions Search | `security-sessions-search` | ✅ 已完成 |
| M214 | 服务器音板管理搜索 | Server Soundboard Search | `server-soundboard-search` | ✅ 已完成 |
| M215 | 服务器模板搜索 | Server Templates Search | `server-templates-search` | ✅ 已完成 |
| M216 | 权限模板搜索 | Permission Templates Search | `permission-templates-search` | ✅ 已完成 |
| M217 | 机器人 / Webhook 列表搜索 | Integrations Search | `integrations-search` | ✅ 已完成 |
| M218 | 事件订阅搜索 | EventSub Search | `eventsub-search` | ✅ 已完成 |
| M219 | 封禁申诉搜索 | Appeals Search | `appeals-search` | ✅ 已完成 |
| M220 | 法务持有搜索 | Legal Holds Search | `legal-holds-search` | ✅ 已完成 |
| M221 | 角色列表搜索 | Roles Search | `roles-search` | ✅ 已完成 |
| M222 | 已静音通知来源搜索 | Muted Sources Search | `muted-sources-search` | ✅ 已完成 |
| M223 | 角色成员归属搜索 | Role Members Search | `role-members-search` | ✅ 已完成 |
| M224 | 本地静音成员搜索 | Voice Local Muted Search | `voice-local-muted-search` | ✅ 已完成 |
| M225 | 权限页角色标签搜索 | Permission Roles Search | `permission-roles-search` | ✅ 已完成 |
| M226 | 通知中心单条移除 | Notification Dismiss | `notification-dismiss` | ✅ 已完成 |
| M227 | 话题回复搜索 | Thread Replies Search | `thread-replies-search` | ✅ 已完成 |
| M228 | 编辑历史搜索 | Edit History Search | `edit-history-search` | ✅ 已完成 |
| M229 | 已读回执读者搜索 | Read Receipts Search | `read-receipts-search` | ✅ 已完成 |
| M230 | 语音管理列表搜索 | Voice Manager Search | `voice-manager-search` | ✅ 已完成 |
| M231 | 群组成员搜索 | Group Members Search | `group-members-search` | ✅ 已完成 |
| M232 | 群组添加成员搜索 | Group Add Search | `group-add-search` | ✅ 已完成 |
| M233 | 群组自定义角色搜索 | Group Roles Search | `group-roles-search` | ✅ 已完成 |
| M234 | 群组通话参与者搜索 | Group Call Participants Search | `group-call-participants-search` | ✅ 已完成 |
| M235 | 频道权限覆盖角色搜索 | Channel Perm Roles Search | `channel-perm-roles-search` | ✅ 已完成 |
| M236 | 频道批量权限频道搜索 | Channel Batch Search | `channel-batch-search` | ✅ 已完成 |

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

### M91 自定义状态过期（完成）

- 自定义状态支持 30 分钟–7 天自动清除，也可永久。
- 到期后读取即时屏蔽，后台扫描落库清除并通知本人与好友。
- 账户设置新增时长色板与自动清除提示。

### M92 成员审核备注（完成）

- 新增成员私有审核备注表与列表/添加/删除接口，需 `KICK_MEMBERS`。
- 成员菜单新增审核备注浮层，支持历史、添加、删除与错误提示。
- 备注不广播，添加/删除写入审计；离线保留本地演示。

### M93 CI 质量门禁（完成）

- CI 新增 OpenSpec 严格校验，迁移改为全链降级再升级。
- 新增 `scripts/ci-local.sh` 与 CI 对齐，`--full` 追加音视频构建与 e2e。
- 运维文档与 README 补充本地门禁说明。

### M94 审核备注搜索导出（完成）

- 新增审核备注 CSV 导出接口，复用权限校验与 CSV 转义。
- 浮层支持按正文/作者本地搜索，并可复制当前结果为 CSV。
- 空结果、成功与失败均有明确提示。

### M95 频道收藏（完成）

- 新增频道收藏表与列表/收藏/取消接口，仅限已加入服务器的频道。
- 频道菜单可收藏/取消收藏，侧栏顶部「收藏」区展示未读与静音状态。
- 收藏跨设备同步，离线保留本地快照，失败回滚并提示。

### M96 共享控件英文文案（完成）

- 共享菜单、成员菜单、设置表单与按钮在控件内部统一翻译。
- 补齐 52 条菜单/表单/按钮英文文案。
- 动态菜单项（如好友分组名）保持原文不翻译。

### M97 状态自定义清除分钟（完成）

- 自定义状态支持 1–10080 分钟任意清除时长与回车应用。
- 非法输入本地提示且不改变选择，非预设时长高亮自定义入口。
- 新增「清除状态」一键清空文本与过期时间。

### M98 审核备注过滤（完成）

- 列表与 CSV 导出支持按作者与天数过滤，非法天数 422。
- 浮层新增作者与时间芯片，搜索继续叠加在结果上。
- 空结果区分「暂无备注」与「没有匹配」。

### M99 设置页英文补齐（完成）

- 补齐 134 条设置页小标题、字段标签、说明与空状态英文文案。
- 规则芯片与加成按钮在控件内部翻译，占位符原样保留。
- English UI 下设置页不再中英混排。

### M100 收藏频道排序（完成）

- 收藏频道新增 position 与部分重排接口。
- 频道菜单支持收藏上移/下移，侧栏按保存顺序展示。
- 排序失败回滚并提示。

### M101 服务器模板分享（完成）

- 新增服务器模板表、分享码与保存/列表/删除/公开摘要接口。
- 创建服务器支持模板码，按结构铺分类与频道并累计使用次数。
- 服务器设置新增模板页，新建弹层支持填写模板码。

### M102 模板结构预览（完成）

- 公开模板摘要返回分类与频道结构预览。
- 新建弹层支持按钮/Enter 预览模板码，展示名称、使用次数与结构。
- 修改模板码清空旧预览，无效码与离线均有提示。

### M103 设置搜索关键词（完成）

- 14 个用户设置分类补充中英文功能关键词。
- 搜索同时匹配两种语言的标题与关键词，空查询显示全部。
- 新增纯函数与单元测试覆盖跨语言搜索。

### M104 资料卡共同关系（完成）

- 资料卡接入共同服务器、共同好友与共同私信。
- 打开时按 user_id 拉取并用本地索引映射名称，关闭/切换清空。
- 服务端补充共同关系测试；本人与离线不请求。

### M105 共同关系跳转（完成）

- 共同服务器芯片可切换到对应服务器并关闭资料卡。
- 共同好友芯片可打开对方资料卡。
- 目标不存在时点击无副作用，共同私信保持只读。

### M106 模板公开目录（完成）

- 新增公开模板目录接口，支持搜索、数量限制与使用次数排序。
- 新建服务器弹层展示热门模板芯片，点击填入模板码并预览。
- 目录排序、搜索与 limit 均有服务端测试。

### M107 探索页模板目录（完成）

- 探索页新增服务器/模板模式切换与模板卡片网格。
- 支持按名称/说明本地搜索，展示使用次数、结构规模与分享码。
- 「用模板创建」直接填入模板码并预览结构。

### M108 模板详情弹层（完成）

- 模板卡片新增「查看结构」，弹层展示分类与频道明细。
- 详情加载/失败状态明确，保留模板基础信息。
- 详情内可直接用模板创建并预填模板码。

### M109 模板应用到服务器（完成）

- 新增模板合并接口，按名称去重补齐分类与频道并累计使用次数。
- 模板详情新增「应用到服务器」选择器，成功后提示。
- 应用到当前服务器时实时刷新结构。

### M110 模板举报与下架（完成）

- 新增模板举报表、去重举报与平台管理员通知。
- 管理员可下架/恢复模板，下架后目录、摘要与按码创建均不可见。
- 模板详情新增举报弹层，支持原因与补充说明。

### M111 模板审核管理页（完成）

- 用户设置新增平台管理员可见的「模板审核」分类。
- 展示待处理举报详情并提供下架/驳回操作。
- 补全加载、空状态、失败提示与搜索关键词。

### M112 加入审批（完成）

- 服务器新增 join_approval 开关与加入申请表。
- 发现页加入在开启审批时创建/复用申请并通知所有者。
- 新增待处理申请列表、通过（复用成员加入流程）、拒绝接口与设置页。

### M113 加入申请通知跳转（完成）

- 新增「加入申请」通知类型并对齐系统筛选。
- 点击申请通知跳到服务器「加入申请」页，结果通知跳到对应服务器。
- 拒绝申请时通知申请人；水合与实时通知共用映射。

### M114 邀请加入审批（完成）

- 加入申请记录来源邀请码，开启审批时接受邀请返回 pending。
- 审批通过才消耗邀请次数并写入使用记录，拒绝不消耗。
- 客户端接受邀请收到 pending 时提示等待审批。

### M115 加入申请角标（完成）

- 打开服务器设置时静默拉取待处理数量，侧栏「加入申请」显示角标。
- 收到当前服务器申请通知时更新角标或刷新列表。
- 处理申请后数量同步；侧栏分类文案接入翻译。

### M116 拒绝理由与申请冷却（完成）

- 加入申请记录拒绝理由与决策时间，拒绝通知附带原因。
- 被拒后 24 小时内发现页/邀请再申请返回 403，冷却结束可复用原记录。
- 管理端拒绝改为理由弹层，Enter 或按钮提交。

### M117 译文逐条查看原文（完成）

- 开启隐藏原文后，每条译文提供「查看原文 / 收起原文」。
- 按消息键临时展开，互不影响；不写入持久化。
- 全局关闭隐藏原文时不显示按钮。

### M118 概览加入申请入口（完成）

- 服务器概览新增待处理加入申请卡片，显示数量与申请人。
- 有待处理时提供「查看加入申请」直达入口。
- 打开设置静默拉取并清理上一服务器的旧列表。

### M119 批量展开收起原文（完成）

- 语言设置新增「全部展开原文 / 全部收起原文」。
- 覆盖本次运行已加载的频道、私信与群组消息。
- 新消息保持默认隐藏；不写入持久化。

### M120 审核备注批量导出（完成）

- 新增全服务器审核备注查询与 CSV 导出接口，支持作者/天数过滤。
- 成员页新增「导出审核备注」，复制 CSV 到剪贴板并提示条数。
- 无权限、离线、失败均有提示。

### M121 模板使用统计（完成）

- 新增模板使用记录表，创建服务器与合并应用时写入。
- 新增统计接口返回总使用、近 30 天、最近使用时间与每模板明细。
- 服务器模板页展示汇总与单模板近期统计。

### M122 模板统计明细（完成）

- 统计接口新增 create/apply 分布与 Top 5 使用者。
- 改为单次查询内存聚合，减少数据库往返。
- 模板页展示创建/应用次数与常用使用者。

### M123 模板每日趋势（完成）

- 统计接口新增最近 14 天每日使用次数（缺失补 0）。
- 模板页展示 14 根归一化迷你柱状图，无使用日为灰色基线。

### M124 清理旧审核备注（完成）

- 新增按天数清理审核备注接口与审计记录。
- 成员页新增「清理旧备注」弹层，默认 30 天，非法输入本地提示。
- 清理结果显示在成员页提示位。

### M125 批量处理加入申请（完成）

- 新增批量通过/拒绝接口（最多 50 条），复用审批与拒绝流程。
- 加入申请页新增「全部通过」，成功后刷新结构、列表与角标。
- 非 pending 或不存在的 ID 计入 skipped。

### M126 加入申请分页加载（完成）

- 新增分页接口（before 游标、limit 1–50、items/has_more/total）。
- 加入申请页每页 20 条并提供加载更多，按 ID 去重。
- 角标改为 limit=1 仅取总数；未全部加载时不显示全部通过。

### M127 加入申请状态筛选（完成）

- 加入申请页新增待处理/已通过/已拒绝筛选。
- 历史记录显示状态与拒绝理由，角标只统计待处理。
- 全部通过仅在待处理且已加载全部时显示。

### M128 入群问题（完成）

- 服务器支持设置入群问题，发现页申请记录问题快照与回答。
- 探索页加入带问题服务器时弹出回答弹层；概览可编辑问题。
- 管理端申请列表显示问题与回答（邀请申请回答为空）。

### M129 模板目录排序与趋势标签（完成）

- 公开模板目录新增热门/最新排序参数与非法值校验。
- 探索页模板目录新增排序芯片并重新拉取。
- 模板趋势图补充近 14 天起止日期标签。

### M130 多个入群问题（完成）

- 服务器 `join_questions` 支持最多 3 个问题（每个 1–200 字），`join_question` 保留首题兼容。
- 申请记录整组 `questions` / `answers` 快照，重复申请覆盖；邀请申请写入等长空回答。
- 概览支持添加/移除问题并失败回滚；发现页弹层按问题数量渲染 1–3 个输入框。
- 加入申请行逐题展示序号、问题与回答（缺失回退旧字段）。

### M131 审核备注归档与恢复（完成）

- `member_notes.archived` 字段与迁移；归档/恢复接口幂等并写入审计日志。
- 列表与导出接口支持 `archived=active/archived/all`，默认仅未归档；响应包含 `archived`。
- 审核备注浮层新增「未归档 / 已归档 / 全部」筛选、归档标记与归档/恢复操作，离线模式本地切换。
- 清理旧备注仍按时间删除全部（包含已归档）。

### M132 语音 Deafen 真实静音与同步（完成）

- 语音引擎新增 `SetDeafen`，真正禁用全部远端音频轨道；Deafen 期间新订阅保持静音，本地静音集合仍正交保留。
- 引擎启动/重连按已保存耳机偏好下发 Deafen；底栏与语音房间/群组通话新增耳机开关。
- `voice_participants.deaf` 与 `group_call_participants.deaf` 字段及迁移，语音与群组通话状态接口同步并返回 `deaf`。
- 语音房间与群组通话参与者行展示本人 Deafen 或他人 `deaf` 图标。

### M133 语音治理权限与服务器 Deafen（完成）

- 新增 `MUTE_MEMBERS`、`DEAFEN_MEMBERS` 权限（共 15 项），旧 `MANAGE_CHANNELS` 继续兼容；角色模板与种子同步。
- 语音治理按动作校验权限，新增 `deafen`/`undeafen` 动作与 `voice_participants.server_deaf`。
- 被服务器 Deafen 的成员强制静音全部远端音频且无法自行解除，管理员解除后恢复本地偏好。
- 语音房间按有效权限显示静音、关闭画面/共享、服务器 Deafen 与移出按钮。

### M134 移动语音成员（完成）

- 新增 `MOVE_MEMBERS` 权限（共 16 项），角色模板与种子同步；旧 `MANAGE_CHANNELS` 继续兼容。
- `PATCH /voice/{room}/participants/{identity}` 支持 `action=move` 与 `channel_id`，校验同服务器语音/Stage 频道且不能与当前频道相同。
- 移动成功后删除旧房间投影并通过 `moderated.action=move` / `target_channel_id` 广播；被移动客户端自动切换并加入目标频道。
- 语音房间参与者行新增移动按钮与同服务器语音/Stage 频道选择列表。

### M135 服务器静音强制状态（完成）

- `voice_participants.server_muted` 字段与迁移；管理员 mute/unmute 写入并广播。
- 被服务器静音的成员无法通过 `PUT /voice/{room}/me` 或客户端麦克风按钮自行开麦；仅管理员解除。
- 管理员解除后恢复本人本地麦克风偏好并重新同步；本地静音与服务器静音保持正交。
- 语音房间/底栏/头部/Stage 使用有效麦克风状态，参与者行显示「服务器静音」。

### M136 语音频道人数上限（完成）

- `channels.user_limit` 字段与迁移（0–99，0 表示不限）；非语音/Stage 频道设置返回 400。
- 加入语音/Stage 时校验人数上限，满员返回 409；房间内成员重连不占新名额，离开后释放。
- 频道菜单新增「设置人数上限」弹层，乐观保存并在失败时回滚；侧栏与收藏行显示人数上限标签。

### M137 语音频道状态（完成）

- 新增 `SET_VOICE_CHANNEL_STATUS` 权限（共 17 项），角色模板与种子同步。
- `channels.voice_status` 字段与迁移；`PATCH /channels/{id}/voice-status` 支持设置/清空，校验语音/Stage 类型、权限与 100 字上限，写审计并广播。
- 频道菜单新增「设置语音频道状态」弹层，乐观保存、失败回滚；侧栏/收藏行第二行与语音房间副标题展示状态。

### M138 Stage 发言权限与主持管理（完成）

- 新增 `REQUEST_TO_SPEAK` 权限（共 18 项，加入默认基线），角色/频道覆盖可拒绝申请上麦。
- Stage 席位调整允许发起人（主持人）或 `MANAGE_CHANNELS` 执行，支持邀请发言与降为听众。
- 客户端 Stage 页面：主持人可邀请听众发言、降级其他发言人、允许或拒绝上麦申请；请求失败显示错误提示。

### M139 语音治理角色层级（完成）

- 语音治理动作在权限校验后增加角色层级校验：非所有者且非本人操作时，操作者最高角色必须严格高于目标成员，否则返回 403。
- 适用于静音/取消静音、服务器 Deafen、摄像头/共享关闭、移出与移动成员；所有者与操作自己不受层级拦截。

### M140 语音播放音量与音板静音（完成）

- 输出音量接入语音消息所有播放入口（开始、恢复、变速、seek 重播）。
- 音板本端/远端播放按 `output_volume × soundboard_volume / 100` 生效，并支持本机静音。
- 新增持久化偏好 `soundboard_muted` / `soundboard_volume`；设置页与语音房间音板面板提供快捷控件。

### M141 音板播放权限与服务端校验（完成）

- 新增 `USE_SOUNDBOARD` 权限（共 19 项，加入默认基线），角色/频道覆盖可拒绝。
- 新增 `POST /channels/{id}/soundboard/{sound_id}/play` 校验语音/Stage、`CONNECT_VOICE`、`USE_SOUNDBOARD` 与音效归属；权限接口返回 `use_soundboard`。
- 客户端无权限时隐藏音板入口；在线播放前调用服务端校验，成功后广播与本地播放，失败显示提示。

### M142 语音设备偏好持久化（完成）

- 偏好文件保存已选的输入/输出音频设备 ID 与名称，旧配置缺省兼容。
- 语音引擎启动自动下发已保存的录音/播放设备；设备列表到达时若保存设备不存在则回退首个可用设备并下发。

### M143 输入音量与本地预览音量（完成）

- 语音消息录制的 ffmpeg 滤镜与原生 WAV→Ogg 转码均应用 `input_volume` 增益（0–100%，默认 100%）。
- 麦克风测试回放与语音消息预览回放应用当前 `output_volume`。

### M144 输入灵敏度与语音活动检测（完成）

- 偏好新增 `input_sensitivity`（0–100，默认 50），设置页「语音输入」提供调节与重置。
- 新增灵敏度门限映射（0/50/100 → 35/19/3）与语音活动判定；麦克风测试电平条按门限着色并显示门限与实时状态。
- 语音消息录制期间标记是否检测到语音，预览区显示「未检测到语音」，录音完成提示引导调整灵敏度。

### M145 活动频道联动与一键加入（完成）

- 客户端活动模型保留服务端 `channel_id`（旧快照缺省兼容），同步时按 `channel_id` 解析频道名与类型；本地演示活动按频道名兜底。
- 进行中且绑定语音/Stage 频道的活动卡片新增「加入活动频道」：切换服务器与频道、加入语音房间（已连接幂等）；在线 Stage 自动加入听众并刷新状态。
- 活动未开始/已结束、绑定文字/论坛频道或频道不存在时给出活动提示，不执行加入。

### M146 活动通知本地提醒与点击直达（完成）

- 新增本地事件通知目标 `NotificationTarget::Event`，为通知键、服务器筛选与频道静音提供独立语义。
- 离线/演示聚合通知为已报名活动生成「活动提醒」/「活动已开始」本地通知。
- 点击服务端 `kind=event` 通知或本地事件通知时打开绑定频道、展开日程并选中活动；进行中且绑定语音/Stage 频道时直接加入。

### M147 活动落地频道真实选择（完成）

- 活动创建落地频道改为当前服务器真实频道列表（按分类顺序，排除论坛），优先默认第一个语音/Stage 频道。
- 创建表单展示频道类型图标与名称并循环切换；打开表单、切换服务器与创建前自动校正失效频道；无可用频道时禁止创建并提示。
- 在线创建校验并绑定真实 `channel_id`，离线创建写入真实频道名。

### M148 活动编辑与我发起的筛选（完成）

- 本人发起的未结束活动卡片显示「编辑」，复用创建表单回填标题、描述、分类、真实落地频道、开始偏移与时长并调用 `PATCH /events/{id}`；失败保留表单，成功刷新活动列表。
- 离线/演示模式本地更新活动；编辑同样校验标题与真实频道；会话重置时清理编辑状态。
- 日程筛选新增「我发起的」与计数；发起人识别支持「你」、当前显示名与用户名。
- 客户端同步在线活动时解析 `starts_at` UTC 时间计算准确的相对开始分钟数，编辑回填与状态推导保持一致。

### M149 活动表单取消与删除确认（完成）

- 活动创建/编辑表单底部新增「取消」，关闭表单、清空标题与描述草稿并退出编辑状态。
- 活动删除改为卡片内两步确认（确认删除 / 取消）；关闭日程面板、切换选中活动或重置会话时清理确认态。
- 在线删除返回 403 时提示「只有活动发起人或管理员可以删除活动」。

### M150 活动批量管理与导出（完成）

- 日程面板新增「批量管理」：卡片勾选框、全选当前筛选列表、清空选择与已选数量。
- 批量导出 CSV：有勾选导出所选，否则导出当前筛选可见活动，包含标题/描述/分类/频道/发起人/状态/时间/时长/报名与签到人数并正确转义。
- 批量删除两步确认：离线直接移除本地活动，在线逐个调用 `DELETE /events/{id}` 并汇总部分失败结果，403 映射权限提示。

### M151 按键说话按键可配置（完成）

- 偏好新增 `push_to_talk_key`（默认 V，可选 V/B/N/T，旧配置兼容，非法值回退 V）。
- 全局按下/松开按配置键响应，大小写归一化；切换按键时释放未结束的按键说话状态；重置设置恢复 V。
- 设置页「语音输入」新增「按键说话按键」循环切换与可选按键提示。

### M152 语音频道快捷邀请好友（完成）

- 语音房间底栏新增「邀请好友」按钮与面板，列出最多 8 位好友（在线优先）及在线/离线状态。
- 点击好友发送邀请：在当前语音频道创建 1 小时单次邀请，解析或创建私信会话并发送含频道名与 `discord.gg/{code}` 的私信。
- 发送中防重复点击，成功/失败/离线/缺少会话均写面板提示；离开语音与重置会话清理邀请面板状态。

### M153 按键说话松手延迟（完成）

- 偏好新增 `push_to_talk_release_ms`（0/200/500/1000 ms，默认 0，非法值吸附最近档位），设置页新增「松手延迟」循环行。
- 松开按键后按延迟闭麦；延迟期间重新按住会取消旧计时器保持开麦；切换按键、关闭按键说话、离开语音或重置会话取消待执行闭麦并确保静音。

### M154 语音邀请面板好友搜索（完成）

- 语音房间邀请面板新增「搜索好友」输入框，按名称不区分大小写过滤，在线优先排序后最多展示 8 位。
- 搜索无结果显示「没有匹配的好友」，打开/关闭面板清空搜索词；输入变化即时刷新。

### M155 本地活动提醒系统通知与深链（完成）

- 离线/演示模式下进入提醒窗口或进行中的已报名活动，按通知键去重后触发一次提示音与桌面系统通知（受通知音/系统通知/总开关与免打扰门控）。
- 系统通知携带 `event:{event_id}` 深链，点击后定位活动并打开绑定频道/日程，进行中且绑定语音/Stage 时直接加入。
- 免打扰期间不派发不标记，结束后可补发；重置演示数据/注销时清理已通知集合。

### M156 语音邀请面板最近邀请记录（完成）

- 语音邀请成功发送后记录好友到最近邀请（倒序、去重、最多 8 位）并持久化到偏好 `voice_recent_invites`。
- 邀请面板搜索框下方展示最多 5 位「最近邀请」快捷项，点击可直接再次发送当前语音频道邀请；演示重置清空记录。

### M157 按键说话按键录制监听（完成）

- 按键说话按键支持任意单个字母或数字（大小写归一化，非法值回退 V）；设置页点击「按键说话按键」进入监听，按下目标键即保存，Esc/再次点击/关闭设置取消。
- 监听期间吞掉其他按键与快捷键，进入监听/保存/取消时释放未结束的按键说话状态；说明文案更新为录制方式与松手延迟提示。

### M158 语音邀请排除已在频道好友（完成）

- 邀请面板根据当前语音参与者识别已在频道的好友，行内显示「已在频道」并弱化样式，不再显示「发送邀请」。
- 邀请方法拦截已在频道好友（含最近邀请快捷项），提示「该好友已在当前语音频道」，不创建邀请或发送私信。

### M159 按键说话修饰键组合（完成）

- 按键说话绑定改为组合格式（规范顺序 ctrl+alt+shift+cmd+key），兼容旧单键偏好，设置页显示如 `Ctrl + Shift + V`。
- 录制监听记录 Control/Alt/Shift/Platform 生成组合；按下按完整组合精确匹配，松开只比较主键（允许先松修饰键）。

### M160 活动个人提醒预设扩展（完成）

- 活动卡片提醒快捷项扩展为提前 5 分钟 / 15 分钟 / 1 小时 / 2 小时 / 不提醒，并补充英文文案。
- 服务端补充 2 小时提醒窗口测试：窗口前不投递，进入窗口投递一次且幂等。

### M161 语音邀请发送状态展示（完成）

- 当前语音会话记录成功邀请的好友，邀请面板好友行显示「已邀请」（成功色）而非「发送邀请」；状态优先级：已在频道 > 正在发送 > 已邀请 > 发送邀请。
- 离开语音、切换语音频道或重置会话清空已邀请标记，最近邀请记录保留；补充动作文案纯函数测试。

### M162 活动提醒自定义分钟数（完成）

- 活动卡片为已报名未开始活动新增「−5 / +5」微调按钮，在 0–1440 分钟范围内按 5 分钟调整并复用在线 RSVP / 离线本地保存。
- 预设之外的提醒分钟数显示选中的自定义项（中文「提前 N 分钟」/英文 `N min before`）；边界值无变化时不发请求。

### M163 语音邀请一键邀请全部在线好友（完成）

- 邀请面板新增「邀请全部在线 (N)」按钮：统计在线、未在频道且本次会话尚未邀请的好友；批量创建一条 1 小时配额邀请并逐个发送相同私信。
- 成功好友标记已邀请并写入最近邀请；发送中防重复；无可邀请对象/离线/部分失败均有汇总提示。

### M164 音板面板音效搜索（完成）

- 语音房间音板面板新增「搜索音效」输入框，按音效名称不区分大小写过滤并即时刷新，播放仍对应原音效索引。
- 无匹配时显示「没有匹配的音效」，无音效时保留上传提示。

### M165 音板收藏与最近播放（完成）

- 音效 chip 新增 ☆/★ 收藏切换并持久化 `soundboard_favorites`；播放成功启动时记录最近播放（去重、最多 5 个）并持久化 `soundboard_recent`。
- 音板面板新增「收藏」「最近播放」快捷区，受搜索词过滤，点击播放对应原音效；无字段旧偏好默认空列表。

### M166 音板仅看收藏筛选（完成）

- 音板面板搜索框旁新增「仅看收藏」筛选开关；开启后主网格与最近播放只显示已收藏音效，「收藏」快捷区隐藏。
- 无收藏时显示「暂无收藏音效，点击 ☆ 收藏」，与搜索组合无匹配显示「没有匹配的音效」。

### M167 消息提醒预设扩展与自定义分钟（完成）

- 消息提醒浮层预设扩展为 5 分钟 / 10 分钟 / 1 小时 / 2 小时 / 明天 / 3 天（三列换行）。
- 新增自定义分钟输入（1–10080）与「创建」按钮；非法输入提示且不发请求，成功清空输入；服务端补充 10080 接受、10081/0 拒绝测试。

### M168 语音邀请仅看在线筛选（完成）

- 语音邀请面板搜索框旁新增「仅看在线」筛选 chip；开启后好友列表与最近邀请快捷项只保留在线好友。
- 空态区分有搜索词无匹配「没有匹配的好友」与无在线好友「暂无在线好友」；补充可见性纯函数测试。

### M169 消息提醒回车提交与全部取消（完成）

- 自定义提醒分钟输入支持回车创建，输入变化时清除旧错误提示。
- 提醒浮层「待处理提醒」标题旁新增「全部取消」，逐个调用取消接口后刷新列表；离线时提示无法取消。

### M170 语音邀请汇总与最近记录清空（完成）

- 邀请面板标题旁显示本次会话成功邀请人数「已邀请 N 位」（英文 `Invited N`）。
- 「最近邀请」快捷区新增「清空最近」，清空并持久化最近邀请记录；本次会话已邀请状态保持不变。

### M171 图片附件自动预览开关（完成）

- 偏好新增 `auto_preview_attachments`（默认开启），设置页「文字与图片」新增「自动预览图片附件」开关并替换过时说明。
- 关闭后消息图片附件不自动请求缩略图、仅显示占位图标；点击附件卡片仍按需打开预览；开启保持自动加载与缓存。

### M172 消息提醒通知直达原消息（完成）

- 到期提醒通知改为 `target_kind=reminder`、`target_id=kind:scope_id:message_id`，服务端测试验证编码。
- 客户端水合与实时通知解析提醒目标并保留原消息 ID；点击后打开频道/私信/群组，已加载直接滚动高亮，未加载设置待定位并继续向上分页，旧通知保持兼容。

### M173 日程面板英文动态文案（完成）

- 活动表单开始时间/持续时间标签与报名/取消报名按钮接入英文文案。
- 报名人数摘要接入双语纯函数：英文 `N attending · You're going · Hosted by you`，中文保持原格式。

### M174 日程活动分类筛选（完成）

- 日程面板新增全部分类/社区/语音/游戏/其他分类 chip，与状态筛选和搜索组合生效；状态计数按分类范围重算。
- 切换服务器、演示重置清除分类筛选；分类名称接入英文文案（创建表单同步）。

### M175 活动信息复制分享与双语时间（完成）

- 活动卡片新增复制图标按钮，写入含标题、状态、时间、地点、发起人、时长与描述的剪贴板摘要并提示已复制。
- 活动相对时间标签与分享摘要接入中英文；英文摘要使用 `[Event]`、英文状态/分类与英文相对时间。

### M176 通话记录结果筛选（完成）

- 通话记录面板新增全部/已接通/未接来电/已拒绝/已取消结果筛选，与时间范围、搜索、CSV 导出共同生效。
- 补充结果筛选匹配纯函数测试与英文文案。

### M177 历史记录清空二次确认（完成）

- 通话记录与语音记录面板清空按钮改为两步确认（确认清空/取消）；关闭/重开面板或重置会话复位确认态。
- 确认后执行原清空逻辑并退出确认态。

### M178 语音记录排序切换（完成）

- 语音记录面板新增「最新在前 / 停留最长」排序 chips；停留最长按秒数降序、相同按加入时间倒序。
- 列表与 CSV 导出复用当前排序和筛选结果；补充排序纯函数测试与英文文案。

### M179 通话记录排序切换（完成）

- 通话记录面板新增「最新在前 / 最长通话」排序 chips；最长通话按秒数降序、相同时长按发起时间倒序。
- 列表与 CSV 导出复用当前排序和结果/时间/搜索筛选；补充排序纯函数测试与英文文案。

### M180 图片缓存统计与清空（完成）

- 设置页「数据与存储」新增「图片缓存」分区，显示已缓存图片数量/上限 256 与「清空图片缓存」按钮。
- 清空同时移除渲染图缓存与加载中去重集合，更新最近操作提示；补充缓存 len/clear 测试与英文文案。

### M181 定时消息全部取消（完成）

- 定时消息浮层「待发送」标题行新增「全部取消」，逐个调用取消接口后刷新列表，并汇总成功/失败结果。
- 离线时提示无法取消；补充中英文结果文案纯函数测试。

### M182 收件箱提醒筛选（完成）

- 收件箱来源筛选新增「提醒」，仅显示提醒类型通知并按当前未读/来源范围计数。
- 补充提醒筛选匹配测试。

### M183 搜索中心最近搜索（完成）

- 新增持久化偏好 `recent_searches`（最多 8 条、大小写不敏感去重、最新在前）；回车搜索或点击搜索结果时记录。
- 搜索中心空查询时显示「最近搜索」chips 与清空操作，点击即回填并立即搜索；重置设置/演示重置清空。

### M184 活动复制为草稿（完成）

- 活动卡片新增「副本」按钮：展开创建表单并预填副本标题、描述、分类、真实落地频道、开始时间与时长（已结束活动默认 60 分钟后），不改动原活动。
- 补充副本标题中英文纯函数测试与提示文案。

### M185 定时消息待发送摘要（完成）

- 待发送列表显示文本截断摘要与附件数量；仅附件显示 `N 个附件`，空文本无附件显示「（空消息）」，中英文生效。
- 补充摘要纯函数测试。

### M186 设置页本地静音成员管理（完成）

- 设置页「声音与视频」新增「本地静音的成员」分区，按名称排序列出成员，支持逐条「取消静音」与「全部取消本地静音」。
- 解除时更新持久化集合并向语音引擎下发远端解除静音；无成员时显示空态说明。

### M187 音板收藏清空（完成）

- 音板面板「收藏」区新增「清空收藏」，清空并持久化收藏列表，同时自动关闭「仅看收藏」筛选恢复全部音效。

### M188 音板最近播放清空（完成）

- 音板面板「最近播放」区新增「清空」，清空并持久化最近播放记录并隐藏快捷区；再次播放后重新记录。

### M189 搜索中心快捷筛选（完成）

- 搜索中心空查询时显示「快捷筛选」chips（有图片/有附件/有链接/有回应/已编辑/置顶/今天），点击追加对应操作符并立即搜索，已存在不重复。
- 补充 token 追加纯函数测试与英文文案。

### M190 设置页管理已静音通知来源（完成）

- 设置页「通知」新增「已静音的通知来源」分区，列出各来源并支持逐条「取消静音」与「全部取消静音」，持久化生效。

### M191 语音房间参与者搜索（完成）

- 语音房间面板新增「搜索参与者」输入框，按参与者名称不区分大小写过滤（含本人行），无匹配显示「没有匹配的参与者」。
- 补充匹配纯函数测试与英文文案。

### M192 编辑待发送定时消息正文（完成）

- 服务端新增 `PATCH /scheduled-messages/{id}`：仅作者可修改 pending 消息正文，空正文且无附件返回 400，非本人/不存在 404，非 pending 409；补充测试。
- 客户端待发送项新增「编辑」，展开编辑输入框支持保存/取消；保存成功刷新列表并提示，空正文无附件提示消息不能为空。

### M193 调整待发送定时消息发送时间（完成）

- 服务端 PATCH 支持可选 `send_at` 并沿用 10 秒–30 天校验；新增成功与越界测试。
- 客户端编辑面板新增「提前 10 分钟 / 延后 10 分钟」，PATCH 后刷新列表并提示中英文结果；过早由客户端拦截，服务端失败保留编辑态。

### M194 搜索清除全部过滤条件（完成）

- 搜索中心已应用过滤条件行新增「清除全部」，移除 from/has/before/after/in/mentions/pinned 操作符并保留普通关键词，立即重跑搜索。
- 补充 `strip_search_filters` 纯函数测试与英文文案。

### M195 好友页搜索（完成）

- 好友页顶部新增「搜索好友」输入框，按好友名称或活动状态不区分大小写过滤在线/离线、全部好友分组、收到/发出请求与屏蔽名单，并同步分组计数。
- 无匹配显示「没有匹配的好友」，操作行沿用原索引；补充匹配纯函数测试。

### M196 语音邀请附言（完成）

- 邀请面板新增「邀请附言（可选）」输入框；单人/批量邀请将去空白且最多 200 字的附言换行追加到邀请私信正文。
- 补充附言规范化与消息拼接纯函数测试。

### M197 最近邀请单条移除（完成）

- 最近邀请 chips 增加 × 移除按钮，只移除该好友记录并持久化，不触发邀请、不影响其他最近邀请与本次已邀请状态。
- 补充单条移除纯函数测试。

### M198 最近搜索单条移除（完成）

- 搜索中心「最近搜索」chips 增加 × 移除按钮，只移除该条并持久化，不触发搜索、不影响其他记录。

### M199 消息请求搜索（完成）

- 消息请求面板新增「搜索消息请求」输入框，按发送者或消息预览不区分大小写过滤当前状态筛选下的请求，并同步状态 chip 计数；无匹配显示「没有匹配的请求」。
- 补充请求匹配纯函数测试。

### M200 音板收藏与最近播放单条移除（完成）

- 音板「收藏」与「最近播放」快捷项各增加 × 移除按钮，只移除该音效记录并持久化，不触发播放、不影响其他记录与网格列表。
- 补充两个单条移除纯函数测试。

### M201 待发送定时消息搜索（完成）

- 定时消息弹层待发送列表新增「搜索定时消息」输入框，按正文或附件预览不区分大小写过滤，并区分「暂无待发送消息」与「没有匹配的定时消息」空状态。
- 补充待发送消息匹配纯函数测试。

### M202 置顶消息搜索（完成）

- 置顶消息面板新增「搜索置顶消息」输入框，按作者或正文不区分大小写过滤，保留原序号以确保取消置顶命中正确消息；无匹配显示「没有匹配的置顶消息」。
- 补充置顶消息匹配纯函数测试。

### M203 语音与通话历史单条移除（完成）

- 语音记录与通话记录面板每条记录增加 × 删除按钮，只移除该条本地记录并持久化；通话记录将发起通话区域与删除按钮分离，避免误触发起通话。
- 补充两个单条移除纯函数测试。

### M204 开发者应用搜索（完成）

- 开发者页「我的应用」新增「搜索我的应用」输入框（名称/描述），应用审核页「待审队列」新增「搜索待审应用」输入框（名称/描述/开发者），无匹配显示对应空状态，操作仍按原索引命中应用。
- 补充应用匹配纯函数测试。

### M205 待审服务器搜索（完成）

- 服务器审核页「待审队列」新增「搜索待审服务器」输入框，按名称、描述或所有者不区分大小写过滤，保留原索引以确保通过/拒绝命中正确服务器；无匹配显示「没有匹配的待审服务器。」。
- 补充待审服务器匹配纯函数测试。

### M206 邀请链接列表搜索（完成）

- 服务器邀请设置页「已创建的邀请」新增「搜索邀请链接」输入框，按邀请码、创建者或频道不区分大小写过滤，保留原索引以确保复制/撤销命中正确邀请；无匹配显示「没有匹配的邀请链接」。
- 补充邀请链接匹配纯函数测试。

### M207 服务器表情与命令搜索（完成）

- 服务器表情页新增「搜索表情」输入框（按名称），斜杠命令页「现有命令」新增「搜索命令」输入框（按命令名/描述/回复模板），均不区分大小写并保留原索引以确保删除命中正确项；无匹配显示对应空状态。
- 补充表情与命令匹配纯函数测试。

### M208 举报列表搜索（完成）

- 服务器举报页筛选栏新增「搜索举报」输入框，按举报人、原因或补充说明不区分大小写过滤当前状态筛选下的举报；无匹配显示「没有匹配的举报」。
- 补充举报匹配纯函数测试。

### M209 修复聊天滚动回调列表借用崩溃（完成）

- 修复聊天虚拟列表滚动回调内调用 `is_scrolled_to_end()` 导致 `RefCell already mutably borrowed` panic：改为使用 `ListScrollEvent` 的可见范围、总数与跟随状态判断底部，并传布尔值给 `on_message_scroll`。
- 补充滚动事件底部判断纯函数测试。

### M210 自动审核规则搜索（完成）

- 服务器自动审核页左栏新增「搜索规则」输入框，按规则名称、描述或关键词不区分大小写过滤，保留原索引并保持按规则名选择/保存/删除；无匹配显示「没有匹配的规则」。
- 补充规则匹配纯函数测试。

### M211 加入申请搜索（完成）

- 服务器加入申请页筛选栏新增「搜索加入申请」输入框，按申请人、问题或回答不区分大小写过滤当前状态列表，保留原索引以确保拒绝/通过命中正确申请；无匹配显示「没有匹配的加入申请。」。
- 补充加入申请匹配纯函数测试。

### M212 我的工单搜索（完成）

- 支持与状态页「我的工单」新增「搜索工单」输入框，按主题或正文不区分大小写过滤；无匹配显示「没有匹配的工单。」。
- 补充工单匹配纯函数测试。

### M213 已登录设备搜索（完成）

- 隐私与安全页「已登录设备」新增「搜索已登录设备」输入框，按设备名称或 IP 不区分大小写过滤，保留原索引以确保撤销命中正确会话；无匹配显示「没有匹配的已登录设备。」。
- 补充设备会话匹配纯函数测试。

### M214 服务器音板管理搜索（完成）

- 服务器设置音板管理页新增「搜索音效」输入框，复用音效名称匹配规则，保留原索引以确保删除命中正确音效；无匹配显示「没有匹配的音效」。

### M215 服务器模板搜索（完成）

- 服务器模板页「已保存模板」新增「搜索模板」输入框，按模板名称、说明或模板码不区分大小写过滤，保留原索引以确保复制/删除命中正确模板；无匹配显示「没有匹配的模板。」。
- 补充模板匹配纯函数测试。

### M216 权限模板搜索（完成）

- 服务器权限页已保存权限模板列表新增「搜索权限模板」输入框，按模板名称或创建者不区分大小写过滤，保留原索引以确保对比/应用/删除命中正确模板；无匹配显示「没有匹配的权限模板。」。
- 补充权限模板匹配纯函数测试。

### M217 机器人 / Webhook 列表搜索（完成）

- 机器人 / Webhook 设置页分别为机器人与 Webhook 列表新增「搜索机器人」「搜索 Webhook」输入框，按名称不区分大小写过滤，保留原索引以确保撤销命中正确项；无匹配显示对应空状态。
- 补充名称匹配纯函数测试。

### M218 事件订阅搜索（完成）

- 服务器事件订阅列表新增「搜索事件订阅」输入框，按 URL 或订阅事件名不区分大小写过滤；无匹配显示「没有匹配的事件订阅。」。
- 补充事件订阅匹配纯函数测试。

### M219 封禁申诉搜索（完成）

- 服务器申诉列表新增「搜索申诉」输入框，按用户名称、申诉理由或审核意见不区分大小写过滤；无匹配显示「没有匹配的申诉。」。
- 补充申诉匹配纯函数测试。

### M220 法务持有搜索（完成）

- 服务器保留与法务页法务持有列表新增「搜索法务持有」输入框，按目标类型、目标 ID 或备注不区分大小写过滤；无匹配显示「没有匹配的法务持有。」。
- 补充法务持有匹配纯函数测试。

### M221 角色列表搜索（完成）

- 服务器角色页左侧角色列表新增「搜索角色」输入框，按角色名称不区分大小写过滤，保留原索引以确保选择、上下移与拖拽排序命中正确角色；无匹配显示「没有匹配的角色。」。
- 补充角色匹配纯函数测试。

### M222 已静音通知来源搜索（完成）

- 设置页「已静音的通知来源」新增「搜索已静音来源」输入框，按展示标签或目标键不区分大小写过滤，保留原索引且取消静音仍按目标键生效；无匹配显示「没有匹配的已静音来源。」。
- 补充静音来源匹配纯函数测试。

### M223 角色成员归属搜索（完成）

- 角色详情成员归属列表新增「搜索成员」输入框，按成员名称不区分大小写过滤，保留原索引且点击成员行仍加入/移除当前角色；无匹配显示「没有匹配的成员。」。
- 补充角色成员匹配纯函数测试。

### M224 本地静音成员搜索（完成）

- 设置页「本地静音的成员」新增「搜索已静音成员」输入框，按成员名称不区分大小写过滤，取消静音仍按成员名生效；无匹配显示「没有匹配的已静音成员。」。
- 补充本地静音成员匹配纯函数测试。

### M225 权限页角色标签搜索（完成）

- 服务器权限页「选择角色」区新增「搜索角色」输入框，复用角色名称匹配规则，保留原索引以确保点击标签切换权限角色命中正确角色；无匹配显示「没有匹配的角色。」。

### M226 通知中心单条移除（完成）

- 通知卡片右侧操作列新增「移除」按钮，仅将对应通知 key 加入已移除集合；已移除集合内的通知不在收件箱展示，未读数同步减少，其他通知、已读状态与静音规则保持不变。
- 补充通知 key 幂等移除纯函数测试。

### M227 话题回复搜索（完成）

- 话题面板回复列表上方新增「搜索话题回复」输入框，按回复人或正文不区分大小写过滤，保留原索引；空话题与无匹配分别显示空状态「没有匹配的回复。」。
- 补充话题回复匹配纯函数测试。

### M228 编辑历史搜索（完成）

- 编辑历史浮层新增「搜索编辑历史」输入框，按旧版本正文不区分大小写过滤，保留真实版本序号并保持最近版本在上；无匹配显示「没有匹配的版本。」。
- 补充编辑历史匹配纯函数测试。

### M229 已读回执读者搜索（完成）

- 已读回执详情浮层新增「搜索已读读者」输入框，按读者名称不区分大小写过滤，保留原索引且头部仍显示总读者数；无匹配显示「没有匹配的读者。」。
- 补充读者匹配纯函数测试。

### M230 语音管理列表搜索（完成）

- 语音管理面板列表上方新增「搜索语音消息」输入框，按发送者或标签不区分大小写过滤，勾选与批量操作仍按消息 ID 生效；无匹配显示「没有匹配的语音消息。」。
- 补充语音管理匹配纯函数测试。

### M231 群组成员搜索（完成）

- 群组信息面板成员列表上方新增「搜索群成员」输入框，按成员名称不区分大小写过滤，角色设置与移除仍按成员 ID 生效；无匹配显示「没有匹配的成员。」。
- 补充群组成员匹配纯函数测试。

### M232 群组添加成员搜索（完成）

- 群组信息面板「添加成员」候选列表上方新增「搜索好友」输入框，复用好友匹配规则（名称或活动状态，不区分大小写），无匹配显示「没有匹配的好友」；点击添加仍按好友用户 ID 生效。

### M233 群组自定义角色搜索（完成）

- 群组信息自定义角色列表上方新增「搜索角色」输入框，复用角色名称匹配规则，权限切换与删除仍按角色 ID 生效；无匹配显示「没有匹配的角色。」。

### M234 群组通话参与者搜索（完成）

- 群组通话面板参与者管理列表新增「搜索参与者」输入框，按参与者名称不区分大小写过滤，静音与移出仍按参与者 ID 生效；无匹配显示「没有匹配的参与者。」。
- 补充群组通话参与者匹配纯函数测试。

### M235 频道权限覆盖角色搜索（完成）

- 频道权限覆盖面板角色列表上方新增「搜索角色」输入框，复用角色名称匹配规则，点击角色仍切换到对应角色的频道覆盖；无匹配显示「没有匹配的角色。」。

### M236 频道批量权限频道搜索（完成）

- 频道权限覆盖面板批量应用频道列表上方新增「搜索频道」输入框，按频道名称不区分大小写过滤，勾选与批量应用仍按频道名生效；无匹配显示「没有匹配的频道。」。
- 补充频道匹配纯函数测试。
