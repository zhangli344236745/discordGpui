# Discord 对标与推进计划

> 评估日期：2026-12-01
> 结论：**核心协作（消息、私信、群组、语音/视频、权限、审核、通知）已达到 Discord 的主要使用路径；
> 整体功能覆盖约 70%，距离「功能完整的 Discord」仍有明显差距，距离「可收费的垂直社区产品」主要差法律文本与订阅计费。**

## 差距量化

| 领域 | 估算覆盖 | 已具备 | 主要缺口 |
| --- | --- | --- | --- |
| 基础聊天 | 90% | 频道消息、附件、表情/贴纸/GIF、回应、编辑历史、回复、转发、投票、搜索、提醒、慢速模式、定时消息 | 消息翻译、语音转录 |
| 消息工具 | 88% | 书签、置顶、未读、typing、已读回执、链接预览、通知中心、聊天记录导出 | 全文筛选高级语法 |
| 服务器与权限 | 83% | 分类/频道、角色、13 项权限、频道覆盖、审计、模板、欢迎规则、验证等级、成员超时、角色层级排序与拖拽 | 角色图标、频道权限向导 |
| 私信与群组 | 90% | 1:1/群组、附件、回应、编辑、通话、屏幕共享、邀请/拒绝、成员管理、群公告、管理员角色 | 群组自定义角色/权限位 |
| 语音/视频 | 72% | LiveKit、设备选择、摄像头、屏幕共享暂停、音板、参与者治理、断线恢复、语音消息 | Stage 频道、噪音抑制、按键说话、采样级 seek |
| 发现与增长 | 70% | 公开目录、标签/排序/分页、邀请增长、欢迎屏、加成 | 推荐算法、服务器审核上架、邀请排行榜 |
| 审核与安全 | 78% | 举报、审核队列、自动审核、封禁、保留/法务持有、验证等级、成员超时、审计、错误告警 | 申诉、链接/提及刷屏规则、媒体扫描 |
| Bot 与生态 | 45% | Bot 账号、Webhook、斜杠命令、命令统计、OAuth2 应用安装与目录 v1 | 事件订阅、应用审核与上架流程 |
| 商业化 | 15% | 加成展示、Boost 页面（无支付） | 订阅、Premium 角色、发票/退款、税务 |
| 客户端平台 | 55% | macOS 桌面、双语基础、快捷键、离线回退、macOS 自动更新 | Windows/Linux 正式包、移动/Web、全量翻译 |
| 运维与合规 | 75% | 备份恢复、多实例、指标、日志、错误告警、状态页、安全头 | 法律文本/同意记录（C2）、值班流程、SLA |

**综合判断：功能面约 70%。** 作为中文社区产品可以内测/小规模运营；作为公开收费产品，仍缺 C2（法律）与 C8（计费），以及 P8（移动/Web）与 Windows/Linux 实机验收。

## 第二阶段计划（P 系列）

| 顺序 | 里程碑 | Discord 对标 | OpenSpec change | 状态 |
| --- | --- | --- | --- | --- |
| P1 | 服务器验证等级 | Verification Level | `server-verification-levels` | ✅ 已完成 |
| P2 | 成员超时 | Timeout | `member-timeout` | ✅ 已完成 |
| P3 | 语音消息 | Voice Messages | `voice-messages`、`voice-message-forward-download`、`voice-message-playback-rate` | ✅ 已完成 |
| P4 | Stage 频道 | Stage Channels | `stage-channels` | ✅ 已完成 |
| P5 | Bot OAuth 与应用目录 | Apps / OAuth2 | `bot-oauth-app-directory` | ✅ 已完成（v1 安装令牌） |
| P6 | 自动安装更新 | Auto Update | `auto-update-install` | ✅ 已完成（macOS） |
| P7 | Windows/Linux 正式包 | Desktop Platforms | `desktop-platforms` | ✅ 脚本与平台代码完成 |
| P8 | 移动/Web 客户端 | Mobile/Web | 暂缓 | 需单独产品决策 |
| C2 | 法律文本与注册同意 | Terms / Privacy | `legal-documents-consent` | 已跳过（按用户要求） |
| C8 | 订阅计费 / Boost | Nitro / Boost | 暂缓 | 需商业规则与支付渠道 |

## 执行规则

1. 一次一个 OpenSpec change，完成后归档并更新本文件与 `docs/commercial-readiness.md`。
2. 后端只做 additive 变更；客户端保留离线回退。
3. 每项必须通过 pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
4. P 系列按表顺序推进；C2/C8 需用户明确恢复。
5. 不再要求用户重复描述范围；需要产品决策或外部凭据时才暂停。

## 下一项：P8 移动/Web（暂缓）；Windows/Linux 实机打包验收；C8 计费需产品决策

- 语音消息 P3 已补齐转发保留卡片与下载、变速播放，语音差距见 `docs/voice-messages-gap.md`。
- 消息工具已支持频道/私信/群组聊天记录导出。
- 群组私信已支持群主公告与聊天顶部横幅。
- 群组私信已支持群主/管理员/成员三档角色与管理权限。
- 频道、私信与群组已支持定时文本消息、待发送列表与取消。
- 服务器角色按层级展示，支持拖拽与上移/下移排序，并遵守操作者最高角色边界。
