# 功能审计与剩余缺口

> 审计日期：2026-11-27
> 范围：客户端 `src/`、后端 `server/app/`、主规格库 `openspec/specs/`。
> 说明：本文件只记录「已发现但尚未完成」的缺口，完成后应删除对应条目或标记为已完成。

## 本轮已闭环

| 功能 | 状态 | 说明 |
| --- | --- | --- |
| 消息转发 | ✅ | 在线走 `POST /messages/{id}/forward`，支持频道/私信来源与目标；离线保留本地演示 |
| 频道已读回执 | ✅ | 打开频道拉取 `/channels/{id}/read-states`，显示真实读者 |
| 私信已读回执 | ✅ | `GET /dms/{id}/read-states`，打开私信时刷新读者 |
| WebPush 投递 | ✅ | VAPID 配置后通知提交即异步投递，404/410 自动清理端点；未配置时保持 demo |
| 已读回执实时刷新 | ✅ | `READ_RECEIPT` / `DM_READ_RECEIPT` 事件，当前会话收到他人阅读即刷新 |
| 服务器自定义表情 | ✅ | 新增 `server_emojis` 表与 `/servers/{id}/emojis` 增删查；设置页真实上传/删除，消息 `:name:` 行内渲染 |
| 转发附件完整性 | ✅ | 转发复制附件/缩略图与投票（零票），保留 sticker/gif；私信目标仍只支持正文（私信无附件模型） |
| 贴纸与 GIF 真实资源 | ✅ | `/stickers`、`/gifs/search` 返回 Twemoji 生成的真实 PNG/动画 GIF；消息 `sticker_id`/`gif_id` 落库，客户端在线发送并缓存渲染 |
| 私信附件 | ✅ | 私信可发送附件，序列化返回附件列表；转发到私信/从私信转发均复制附件 |
| 系统外观跟随 | ✅ | 运行中订阅窗口外观变化，仅「跟随系统」时重算色板与组件主题；已真机切换浅/深色确认 |
| 附件真实预览与多附件 | ✅ | 图片附件加载缩略图/原图，多附件全部渲染；通用按需图片缓存与去重 |
| 发送端多附件 | ✅ | 文件对话框多选（≤10），顺序上传后一条消息发送；失败整体重试 |
| 私信贴纸/GIF | ✅ | 私信 `sticker_id`/`gif_id` 落库并按 payload 渲染，与频道行为一致 |
| 桌面系统通知 | ✅ | macOS 通知中心横幅，受开关/免打扰/频道级别过滤；未知会话首条私信改为缓冲补入 |
| 通知点击跳转 | ✅ | terminal-notifier 深链点击后切到频道/私信；未安装时回退普通通知（真实点击待人工授权） |
| 消息回显去重 | ✅ | 水合保留 `client_nonce`，乐观消息/回显/响应按 id 或 nonce 合并；投票幂等；旧快照自动去重 |
| Gateway 缺口恢复 | ✅ | READY 告知 `gap`；客户端重拉结构与当前会话最近窗口，缺失消息补齐且不误删历史 |
| 搜索分页 | ✅ | 服务端单/多来源正确返回 `has_more`；客户端按 `before` 游标加载更多并去重 |
| 链接预览 | ✅ | OpenGraph 抓取 + 缓存 + SSRF 防护；频道/私信消息渲染预览卡，点击系统浏览器打开 |
| 上传进度与取消 | ✅ | 256KB 分片上传，输入区显示真实字节进度与取消；服务端分片临时文件、complete 校验 |
| 长会话性能 | ✅ | 聊天区切换为测高虚拟列表，只构建可见行；增删/裁剪用 splice 保持锚点，频道上限 600 条且可恢复历史 |
| 私信历史分页 | ✅ | 私信支持向上分页、去重前插，并按频道同策略贴底裁剪与恢复 |
| 正文链接可点击 | ✅ | http(s) 链接识别、中文/尾部标点边界处理，点击用系统浏览器打开 |
| 附件真实预览 | ✅ | 预览弹层加载原图，支持打开原文件与复制链接；无 URL 明确提示 |
| 自定义表情选择器 | ✅ | 表情面板展示服务器表情，点击插入 `:name:`，图片未就绪回退名称 |
| 隐私数据导出/删号 | ✅ | 设置数据页可导出账号 JSON；密码确认后软删账号、清空快照并登出 |
| 私信正在输入 | ✅ | 私信 typing 接口与事件，仅双方可见，当前会话展示、忽略自己 |
| 举报与审核队列 | ✅ | 消息菜单举报弹层；服务器设置新增举报页，支持筛选与解决/删除/驳回/升级 |
| 保留策略与法务持有 | ✅ | 服务器设置新增保留与法务页：天数步进保存、持有列表/新增/解除 |
| 附件保存到本地 | ✅ | 预览弹层后台下载并另存，显示下载中/成功/失败 |
| 自定义表情补全 | ✅ | 输入 `:前缀` 提示服务器表情，点击插入完整 token |
| Windows/Linux 打包 | ✅ | Linux tar.gz/desktop/icon、Windows zip 脚本；客户端按平台检查更新 |
| 自动安装更新 | ✅ | 流式下载/sha256 校验；macOS DMG/ZIP 安装、备份回滚、重启提示 |
| Bot 应用目录 | ✅ | 应用创建/发布/安装/安装列表/令牌轮换；集成页一键安装（v1 安装令牌） |
| Stage 频道 | ✅ | stage 频道类型；主题/发言者/听众/上麦申请；STAGE_UPDATE；加入自动闭麦 |
| 语音上传进度 | ✅ | 分片上传真实进度、取消、失败/取消恢复预览、成功清理 |
| 跨平台语音录制 | ✅ | macOS avfoundation、Windows dshow、Linux pulse；DGPUI_VOICE_INPUT 覆盖；ffplay 播放 |
| 语音音质 | ✅ | Ogg Opus 64k VBR、高通/低通、afftdn、dynaudnorm、10 分钟 |
| 录制实时波形 | ✅ | ffmpeg 双输出 PCM、RMS 电平、0.2 秒刷新、背压丢弃 |
| 语音拖动定位 | ✅ | 波形拖动 seek，播放中即时跳转，暂停中更新位置 |
| 语音暂停续播 | ✅ | 保存位置、从位置继续、单实例、自动结束、generation 防旧 ticker |
| 语音消息播放控制 | ✅ | 播放/停止、波形进度、结束复位、单实例 |
| 语音消息预览 | ✅ | 5 分钟录制、计时/取消、预览试听删除发送、RMS 波形与卡片展示 |
| 语音消息 | ✅ | ffmpeg 录制（≤60 秒）；频道/群组/私信；语音卡片播放与持久化 |
| 成员超时 | ✅ | 1 分钟–7 天禁言/解除；消息与回应门禁；成员菜单与列表状态 |
| 服务器验证等级 | ✅ | 0–3 级发言门禁：邮箱验证、账号 5/10 分钟；概览页设置 |
| 国际化与键盘入口 | ✅ | zh/en 偏好持久化；登录页与设置导航双语；⌘, 设置、⌘/ 帮助 |
| 发布签名与更新检查 | ✅ | Developer ID 签名、公证/staple、releases.json、客户端检查更新 |
| 错误聚合与告警 | ✅ | error_events 指纹聚合、OPS_TOKEN 查询、Webhook 冷却告警 |
| 安全响应头与滥用防护 | ✅ | CSP/nosniff/HSTS/no-store；注册/找回/验证/工单限流 |
| 支持与状态 | ✅ | 设置页工单提交/列表；公开 /status 组件状态 |
| 账号找回与邮箱验证 | ✅ | 忘记密码/重置码、邮箱验证状态与验证码入口 |
| 多服务器首屏并发 | ✅ | 每个服务器的启动数据并发拉取，按原顺序汇总；必选/可选失败语义保持 |
| 热点性能 | ✅ | 群消息历史批量序列化（20 条 SELECT ≤ 12）；群列表批量汇总（6 群 SELECT ≤ 10）；私信列表批量汇总（6 会话 SELECT ≤ 10）；首屏 4 个独立请求并发；客户端图片缓存 256 项上限与 FIFO 淘汰 |
| 邀请增长分析 | ✅ | invite_uses 追踪首次加入；累计/去重/近 7 天；邀请设置页增长卡片 |
| 服务器发现 | ✅ | 真实公开服务器、标签/排序/分页、加载更多与真实加入 |
| 语音音板 | ✅ | 服务器音效上传/删除；语音房间播放；LiveKit 数据通道广播；远端本地播放 |
| 消息提醒 | ✅ | 频道/私信/群消息 10 分钟/1 小时/明天；后台扫描投递通知；可查看与取消 |
| 频道慢速模式 | ✅ | 0–21600 秒；普通成员窗口限制 429；管理员豁免；菜单预设与本地冷却 |
| 自定义状态 | ✅ | 资料设置 custom_status；好友/成员/资料卡展示；PRESENCE_UPDATE 实时同步 |
| 群组私信 | ✅ | 创建/成员管理/附件/回应/编辑/删除/回复/typing/历史/通知/未读/通话/视频宫格/来电邀请与倒计时/拒绝超时记录/参与者静音移出/宫格分页聚焦/屏幕共享暂停恢复与共享者标识/编辑历史持久化/群主删除入口/参与者媒体状态/发言高亮与共享自动聚焦/频道语音参与者真实治理/治理权限预判与发言高亮/被管理员静音本端同步/摄像头与共享治理/语音状态断线补偿/语音治理审计/频道媒体状态提示 |

相关变更：`complete-forwarding-and-receipts`、`add-dm-read-receipts`、`add-webpush-delivery`、`add-live-read-receipts`、`add-server-emojis`、`forward-attachment-completeness`、`real-sticker-gif-assets`、`dm-attachments`、`attachment-preview-multi`、`multi-attachment-upload`、`dm-sticker-gif`、`desktop-notifications`、`notification-click-jump`、`fix-duplicate-echo`、`recover-gateway-gaps`、`search-pagination`、`link-previews`、`upload-progress-cancel`、`chat-history-cap`、`dm-history-pagination`、`clickable-links`、`virtual-message-list`、`attachment-preview-real`、`custom-emoji-picker`、`privacy-data-export-delete`、`dm-typing`、`report-moderation`、`retention-legal-hold`、`attachment-download`、`emoji-autocomplete`、`group-dms`、`group-dm-v2`、`group-message-actions`、`group-notifications-unread`、`group-calls`、`group-call-panel`、`group-call-ringing`、`group-call-participant-management`、`group-call-invite-timeout`、`group-screen-share-polish`、`group-message-edit-history`、`voice-room-screen-pause`、`group-call-media-state`、`dm-call-screen-pause`、`group-speaking-autofocus`、`voice-participant-moderation`、`voice-permissions-speaking`、`voice-self-mute-sync`、`voice-camera-screen-moderation`、`voice-state-recovery`、`voice-moderation-audit`、`voice-media-notices`、`performance-hotpaths`、`group-list-batching`、`dm-list-batching`、`startup-parallel-boot`、`custom-status`、`channel-slowmode`、`message-reminders`、`voice-soundboard`、`server-discovery-tags`、`invite-analytics`、`boot-server-parallel`、`account-recovery-ux`、`support-and-status`、`security-hardening`、`error-reporting-alerting`、`release-signing-updates`、`i18n-accessibility`、`server-verification-levels`、`member-timeout`、`voice-messages`、`stage-channels`、`bot-oauth-app-directory`、`auto-update-install`、`desktop-platforms`。

## 仍待完善

### P3：订阅计费 / Boost 商业化

- 现状：`POST /servers/{id}/boost/subscribe` 明确返回 501，仅支持直接加成。
- 影响：符合当前 Demo 定位，但不是完整商用订阅。
- 需要：支付渠道、订阅状态、发票/退款；优先级低于产品核心。

## 建议实施顺序

1. 订阅计费（P3，依赖商业决策）
2. 系统通知点击跳转到对应会话（可选）

每项开始前先建 OpenSpec change，完成后归档并更新本文件。
