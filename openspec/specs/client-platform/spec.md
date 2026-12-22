# client-platform Specification

## Purpose

定义客户端在 macOS、Linux、Windows 的构建与发布流水线，保证 tag 推送即可产出可分发产物，并明确实机验收边界。

## Requirements

### Requirement: 跨平台发布流水线

仓库 SHALL 在 tag 推送时自动构建三平台客户端产物。

#### Scenario: tag 构建

- **WHEN** 推送 `v*` tag
- **THEN** 并行构建 macOS、Linux、Windows 产物

#### Scenario: 手动构建

- **WHEN** 手动触发 workflow
- **THEN** 构建并上传 artifacts，不创建 Release

#### Scenario: 发布

- **WHEN** tag 构建全部成功
- **THEN** 创建 GitHub Release 并附带三平台压缩包

#### Scenario: Linux 依赖

- **WHEN** Linux runner 构建 GPUI
- **THEN** 安装 xkbcommon、Wayland、X11、fontconfig、ALSA 等依赖

#### Scenario: 语音开关

- **WHEN** 手动勾选 voice
- **THEN** 使用 `VOICE=1` 构建；默认 `VOICE=0`

#### Scenario: 实机验收

- **WHEN** 流水线产出安装包
- **THEN** 仍需在目标平台完成安装、登录与音视频验收

### Requirement: 核心界面英文化

客户端 SHALL 在语言设为 English 时翻译核心聊天、语音与通话界面。

#### Scenario: 切换语言

- **WHEN** 用户在设置中选择 English
- **THEN** 已覆盖的核心界面立即显示英文

#### Scenario: 聊天头部

- **WHEN** 显示在线状态、群成员数或通话状态
- **THEN** 使用当前语言的文案

#### Scenario: 输入框

- **WHEN** 显示发送、取消、回复、成员选择或语音上传
- **THEN** 使用当前语言的文案

#### Scenario: 语音房间

- **WHEN** 显示静音、摄像头、共享、区域、诊断或音板
- **THEN** 使用当前语言的文案

#### Scenario: 通话

- **WHEN** 显示通话记录、群组通话控制或摘要卡片
- **THEN** 使用当前语言的文案

#### Scenario: 动态文本

- **WHEN** 文案包含人数、时长、相对时间或网络指标
- **THEN** 按语言选择对应模板

#### Scenario: 未覆盖文案

- **WHEN** 字符串尚未加入英文表
- **THEN** 回退中文，不影响功能

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 继续使用上次选择的语言

### Requirement: 设置页英文化

客户端 SHALL 在 English 下翻译设置页主要结构与常用选项。

#### Scenario: 页面标题

- **WHEN** 打开声音、通知、外观等设置页
- **THEN** 标题与说明使用英文

#### Scenario: 开关与说明

- **WHEN** 显示设置开关
- **THEN** 标题与描述使用英文

#### Scenario: 设备与音量

- **WHEN** 显示输入/输出设备、音量、帧率等行
- **THEN** 标签与按钮使用英文

#### Scenario: 分组标题

- **WHEN** 显示设置分组
- **THEN** 分组标题使用英文

#### Scenario: 未覆盖文案

- **WHEN** 设置页字符串未收录
- **THEN** 回退中文，不影响功能

#### Scenario: 英文渲染

- **WHEN** 以 en-US 且直接打开设置页启动
- **THEN** 页面正常渲染，不崩溃

### Requirement: 设置页动态状态英文化

客户端 SHALL 在 English 下翻译设置页动态状态与自定义说明。

#### Scenario: 音频处理状态

- **WHEN** 已连接语音并显示音频处理模式
- **THEN** 显示 Current/Off/Hardware/Software 等英文

#### Scenario: 麦克风测试状态

- **WHEN** 录音中或测试完成
- **THEN** 状态、开始/停止与回放使用英文

#### Scenario: 摄像头提示

- **WHEN** 未加入语音或平台不支持摄像头
- **THEN** 提示使用英文

#### Scenario: 服务状态

- **WHEN** 显示整体状态、组件状态或最近降级
- **THEN** 使用英文状态文案

#### Scenario: SLA

- **WHEN** 显示采样、每日可用率、检查/降级次数或事件分钟
- **THEN** 数字格式不变，文案使用英文

#### Scenario: 运营/开发者

- **WHEN** 显示加载状态或近 7/30/N 天
- **THEN** 使用英文文案

### Requirement: 消息工具英文化

客户端 SHALL 在 English 下翻译消息工具、通知面板与帮助/举报弹窗。

#### Scenario: 消息操作

- **WHEN** 打开消息操作菜单
- **THEN** 回复、编辑、删除、转发、收藏等使用英文

#### Scenario: 送达状态

- **WHEN** 显示自己消息的送达状态
- **THEN** Sending/Sent/Delivered/Read 等使用英文

#### Scenario: 投票

- **WHEN** 显示投票选项与票数
- **THEN** votes/single choice/multiple choice/Ended 使用英文

#### Scenario: 未读与话题

- **WHEN** 显示未读定位或话题回复徽标
- **THEN** 使用英文计数模板

#### Scenario: 收件箱

- **WHEN** 显示收件箱操作
- **THEN** Mark all read/Mark unread/Mute/Clear 使用英文

#### Scenario: 帮助中心

- **WHEN** 打开帮助中心
- **THEN** 标题、分类、要点与空状态使用英文

#### Scenario: 举报/申诉

- **WHEN** 打开举报或申诉弹窗
- **THEN** 标题、说明与提交按钮使用英文

#### Scenario: 未覆盖文案

- **WHEN** 字符串未收录
- **THEN** 回退中文，不影响功能

### Requirement: 论坛与发现页英文化

客户端 SHALL 在 English 下翻译论坛、话题、发现页与群组信息的主要界面。

#### Scenario: 论坛列表

- **WHEN** 显示帖子数、回帖数、相对时间、空状态
- **THEN** 使用英文文案与计数模板

#### Scenario: 发帖

- **WHEN** 打开发帖编辑器
- **THEN** 标题、正文、标签、发布按钮使用英文

#### Scenario: 帖子状态

- **WHEN** 帖子被锁定或置顶
- **THEN** Locked/Pin/Unlock 等使用英文

#### Scenario: 话题

- **WHEN** 打开话题面板
- **THEN** 标题、发送提示与空状态使用英文

#### Scenario: 发现页

- **WHEN** 显示推荐、筛选计数、成员数或加入按钮
- **THEN** 使用英文

#### Scenario: 预览

- **WHEN** 显示服务器详情、成员预览或频道试读
- **THEN** 界面标签使用英文，服务器/频道名保持原文

#### Scenario: 群组信息

- **WHEN** 打开群组信息或创建群组
- **THEN** 固定界面文案使用英文

#### Scenario: 未覆盖文案

- **WHEN** 字符串未收录
- **THEN** 回退中文，不影响功能

### Requirement: 弹窗与面板英文化

客户端 SHALL 在 English 下翻译 UI 目录中的直接静态文案。

#### Scenario: 创建流程

- **WHEN** 打开创建服务器、频道、活动、投票或分组
- **THEN** 标题、按钮与提示使用英文

#### Scenario: 好友与搜索

- **WHEN** 使用好友、消息请求、搜索中心或快捷切换器
- **THEN** 固定文案与空状态使用英文

#### Scenario: 频道与服务器设置

- **WHEN** 打开频道/服务器设置与权限覆盖
- **THEN** 标签、按钮与说明使用英文

#### Scenario: 提醒与定时

- **WHEN** 使用提醒、定时消息、编辑历史或草稿
- **THEN** 固定文案使用英文

#### Scenario: 语音相关弹窗

- **WHEN** 使用屏幕选择、语音历史、摄像头预览或共享区域
- **THEN** 固定文案使用英文

#### Scenario: 未覆盖文案

- **WHEN** 字符串未收录
- **THEN** 回退中文，不影响功能

### Requirement: 核心动态文案英文化

客户端 SHALL 在 English 下翻译聊天、语音与搜索的核心动态文案。

#### Scenario: 新消息

- **WHEN** 显示未读分隔线
- **THEN** 使用英文计数与「jump to latest」

#### Scenario: 转发与回复

- **WHEN** 显示转发来源或回复引用
- **THEN** 使用 English「Forwarded from / Replying to」

#### Scenario: 译文与语音

- **WHEN** 显示译文标题、语音播放列表或语音管理
- **THEN** 使用英文模板与原有计数

#### Scenario: 搜索

- **WHEN** 显示搜索结果标题
- **THEN** 使用英文引号与「results」

#### Scenario: 欢迎语

- **WHEN** 会话为空
- **THEN** 使用 English「Welcome to #channel」

#### Scenario: 回归守卫

- **WHEN** UI 新增直接中文 `.child("...")` 未包装
- **THEN** i18n 测试失败并指出文件与行

### Requirement: 管理页动态统计英文化

客户端 SHALL 在 English 下翻译设置页与服务器设置页的动态统计文案。

#### Scenario: 应用审核

- **WHEN** 显示权限数、评分、安装数或审核意见
- **THEN** 使用英文模板，数字与评分不变

#### Scenario: 数据与免打扰

- **WHEN** 显示消息/频道数、快照条目、免打扰时段或周几
- **THEN** 使用英文

#### Scenario: 值班与覆盖率

- **WHEN** 显示值班窗口、班次或覆盖率
- **THEN** 使用英文

#### Scenario: Bot/Webhook

- **WHEN** 显示 Bot 消息数、最近活动、Webhook 投递与最近状态
- **THEN** 使用英文

#### Scenario: 权限与成员

- **WHEN** 显示权限、频道、等级、邀请、成员总数或举报原因
- **THEN** 使用英文标签

#### Scenario: 趋势

- **WHEN** 显示近 7/30/N 天趋势
- **THEN** 使用英文时间范围

#### Scenario: 未覆盖文案

- **WHEN** 动态字符串尚未分支
- **THEN** 回退中文，不影响功能

### Requirement: 跨平台编译检查

仓库 SHALL 在 CI 中检查 Linux 与 Windows 客户端编译。

#### Scenario: PR 触发

- **WHEN** 提交 PR 或推送主分支
- **THEN** 运行 macOS 测试与 Linux/Windows `cargo check`

#### Scenario: Linux 依赖

- **WHEN** Linux runner 编译 GPUI
- **THEN** 安装 X11/Wayland/xkbcommon/fontconfig/ALSA/OpenSSL/Vulkan/GL 依赖

#### Scenario: Windows 编译

- **WHEN** Windows runner 编译客户端
- **THEN** 不依赖额外系统包并完成 `cargo check`

#### Scenario: 失败隔离

- **WHEN** 一个平台编译失败
- **THEN** 另一平台仍继续执行并被分别报告

#### Scenario: 实机验收边界

- **WHEN** CI 编译通过
- **THEN** 仍需在目标平台完成安装、登录与音视频验收

### Requirement: 服务器设置动态补充英文化

客户端 SHALL 在 English 下翻译服务器设置剩余动态统计。

#### Scenario: 权限模板对比

- **WHEN** 显示模板版本、新增或缺失角色
- **THEN** 使用英文标签，角色名保持原文

#### Scenario: 值班

- **WHEN** 显示当前轮班/兜底或空档时长
- **THEN** 使用英文

#### Scenario: 集成

- **WHEN** 显示 token/URL 提示、命令调用次数或峰值
- **THEN** 使用英文

#### Scenario: 邀请增长

- **WHEN** 显示邀请人数/次数、累计加入、去重用户或上限
- **THEN** 使用英文

#### Scenario: 审计与成员

- **WHEN** 显示审计总条数、筛选计数或成员全部计数
- **THEN** 使用英文

#### Scenario: 未覆盖文案

- **WHEN** 动态字符串尚未分支
- **THEN** 回退中文，不影响功能

### Requirement: 面板动态文案国际化

客户端 SHALL 在英文界面下把面板与通话动态模板显示为英文。

#### Scenario: 数量模板

- **WHEN** 英文界面展示好友数、成员数、频道数或回帖数
- **THEN** 使用英文数量单位与语序

#### Scenario: 时间模板

- **WHEN** 英文界面展示相对时间或通话时长
- **THEN** 使用英文单位（m/h/d、s/min/h）

#### Scenario: 带参标题

- **WHEN** 英文界面展示邀请、搜索结果、语音记录或通知标题
- **THEN** 标题与参数均为英文文案

#### Scenario: 中文界面

- **WHEN** 语言为简体中文
- **THEN** 保持原有中文文案不变

#### Scenario: 回归守卫

- **WHEN** 运行 cargo test
- **THEN** 新增动态模板断言通过，静态直出守卫仍通过

### Requirement: 消息工具与发现页国际化

客户端 SHALL 在英文界面下把消息工具、论坛与发现页的条件文案和动态模板显示为英文。

#### Scenario: 消息工具面板

- **WHEN** 英文界面打开定时消息、转发、收件箱、话题或编辑历史
- **THEN** 标题、空状态、计数与提示均为英文

#### Scenario: 论坛条件文案

- **WHEN** 英文界面展示空论坛、置顶/锁定状态或无正文帖子
- **THEN** 使用英文文案

#### Scenario: 发现页

- **WHEN** 英文界面切换分类或查看服务器详情
- **THEN** 分类 Chip、加载状态、加入状态与规则标题均为英文

#### Scenario: 筛选值

- **WHEN** 英文界面选择分类
- **THEN** 仅显示文案变化，内部筛选值仍匹配原分类

#### Scenario: 中文界面

- **WHEN** 语言为简体中文
- **THEN** 保持原有中文文案

#### Scenario: 回归

- **WHEN** 运行 cargo test
- **THEN** 静态直出守卫与既有测试通过

### Requirement: 语音通话与设置动态文案国际化

客户端 SHALL 在英文界面下把语音/视频、通话、屏幕共享、日程与相关设置动态文案显示为英文。

#### Scenario: 私信通话

- **WHEN** 英文界面正在呼叫或通话
- **THEN** 呼叫状态、摄像头关闭提示与通话副标题为英文

#### Scenario: 设备信息

- **WHEN** 英文界面打开摄像头预览
- **THEN** 设备、画质与分辨率标签为英文

#### Scenario: 屏幕共享

- **WHEN** 英文界面选择屏幕或区域
- **THEN** 分组标题与选区百分比提示为英文

#### Scenario: 日程与帮助

- **WHEN** 英文界面查看日程或帮助中心
- **THEN** 分钟单位、列表标题与文档计数为英文

#### Scenario: 邀请设置

- **WHEN** 英文界面查看邀请统计与上限
- **THEN** 次数/人数与「不限」均为英文

#### Scenario: 中文界面

- **WHEN** 语言为简体中文
- **THEN** 保持原有中文文案

### Requirement: 服务器管理页长尾国际化

客户端 SHALL 在英文界面下把服务器管理页的条件文案与动态计数显示为英文。

#### Scenario: 成员与审核

- **WHEN** 英文界面查看成员筛选、封禁、值班或审核提示
- **THEN** 计数、当前标记与提示为英文

#### Scenario: 加成

- **WHEN** 英文界面查看加成等级与进度
- **THEN** 次数、剩余次数与已解锁状态为英文

#### Scenario: 机器人与 Webhook

- **WHEN** 英文界面查看机器人、Webhook 或命令统计
- **THEN** 空状态、投递状态与调用次数为英文

#### Scenario: 权限与法务

- **WHEN** 英文界面查看权限范围、未知频道或法务持有备注
- **THEN** 使用英文文案

#### Scenario: 中文界面

- **WHEN** 语言为简体中文
- **THEN** 保持原有中文文案

### Requirement: 活动开始提醒

客户端 SHALL 允许已报名成员选择活动开始前的提醒时间。

#### Scenario: 设置提醒

- **WHEN** 成员已报名且活动尚未开始
- **THEN** 卡片显示提前 15 分钟、提前 1 小时与不提醒三个档位

#### Scenario: 修改提醒

- **WHEN** 成员切换提醒档位
- **THEN** 服务端更新报名记录并允许重新计算投递

#### Scenario: 不提醒

- **WHEN** 成员选择不提醒
- **THEN** 该报名不再产生活动提醒

#### Scenario: 取消报名

- **WHEN** 成员取消报名
- **THEN** 提醒设置与已投递标记一并删除

#### Scenario: 离线回退

- **WHEN** 客户端处于离线演示
- **THEN** 本地活动卡片仍可切换提醒档位

### Requirement: 活动签到入口

客户端 SHALL 在进行中的已报名活动上提供签到入口。

#### Scenario: 进行中

- **WHEN** 活动进行中且当前用户已报名
- **THEN** 卡片显示签到或已签到按钮

#### Scenario: 出席统计

- **WHEN** 卡片展示活动
- **THEN** 显示签到人数

#### Scenario: 离线回退

- **WHEN** 客户端处于离线演示
- **THEN** 本地切换签到状态并更新人数

### Requirement: 活动出席 CSV 导出

客户端 SHALL 允许导出活动报名与签到明细。

#### Scenario: 导出入口

- **WHEN** 查看非离线演示活动
- **THEN** 卡片显示出席明细导出按钮

#### Scenario: 导出内容

- **WHEN** 用户选择保存位置
- **THEN** 生成含用户、签到状态、签到时间与报名时间的 CSV

#### Scenario: 字段转义

- **WHEN** 显示名包含逗号、引号或换行
- **THEN** 按 CSV 规则转义

#### Scenario: 离线演示

- **WHEN** 活动属于离线演示数据
- **THEN** 不显示导出入口并提示没有出席明细

### Requirement: 活动订阅入口

客户端 SHALL 在活动面板提供日历订阅入口。

#### Scenario: 生成并复制

- **WHEN** 用户点击「订阅日历」
- **THEN** 客户端生成链接、复制到剪贴板并显示提示

#### Scenario: 离线

- **WHEN** 客户端处于离线模式
- **THEN** 提示无法生成订阅链接

### Requirement: 撤销活动订阅

客户端 SHALL 允许撤销服务器活动日历订阅。

#### Scenario: 撤销成功

- **WHEN** 用户点击「撤销订阅」
- **THEN** 客户端调用撤销接口并提示链接已失效

#### Scenario: 旧链接

- **WHEN** 撤销完成
- **THEN** 旧订阅链接请求返回 404

#### Scenario: 离线

- **WHEN** 客户端处于离线模式
- **THEN** 提示无法撤销订阅链接

### Requirement: 活动订阅状态展示

客户端 SHALL 在活动面板展示订阅状态。

#### Scenario: 已开启

- **WHEN** 活动面板打开且订阅有效
- **THEN** 显示「订阅已开启 · 日期」Chip

#### Scenario: 生成后

- **WHEN** 生成订阅成功
- **THEN** 状态与日期刷新

#### Scenario: 撤销后

- **WHEN** 撤销订阅成功
- **THEN** 状态 Chip 消失

### Requirement: 新成员通知开关

客户端 SHALL 允许服务器所有者控制新成员加入通知。

#### Scenario: 开关展示

- **WHEN** 打开服务器设置概览
- **THEN** 显示新成员通知启用/关闭选项

#### Scenario: 切换

- **WHEN** 所有者切换开关
- **THEN** 客户端立即保存；失败时回滚并提示

#### Scenario: 旧快照

- **WHEN** 载入不含该字段的旧快照
- **THEN** 默认开启

### Requirement: 活动个人筛选

客户端 SHALL 支持按报名与签到状态筛选活动。

#### Scenario: 我报名的

- **WHEN** 用户选择「我报名的」
- **THEN** 只显示当前用户已报名的活动

#### Scenario: 我签到的

- **WHEN** 用户选择「我签到的」
- **THEN** 只显示当前用户已签到的活动

#### Scenario: 计数

- **WHEN** 活动面板显示筛选
- **THEN** 每个筛选显示实时数量

#### Scenario: 英文界面

- **WHEN** 语言为英文
- **THEN** 筛选标签显示英文

#### Scenario: 离线

- **WHEN** 客户端使用离线演示数据
- **THEN** 个人筛选同样生效

### Requirement: 活动搜索

客户端 SHALL 支持按关键词搜索活动。

#### Scenario: 匹配字段

- **WHEN** 用户输入关键词
- **THEN** 标题、描述、频道或发起人包含关键词的活动被保留

#### Scenario: 大小写

- **WHEN** 关键词大小写与活动内容不同
- **THEN** 仍能匹配

#### Scenario: 组合筛选

- **WHEN** 已选择状态或个人筛选
- **THEN** 搜索在筛选结果内继续过滤

#### Scenario: 无结果

- **WHEN** 没有活动匹配关键词
- **THEN** 显示「没有匹配的活动」

#### Scenario: 英文界面

- **WHEN** 语言为英文
- **THEN** 搜索占位与空状态为英文

### Requirement: 欢迎频道设置

客户端 SHALL 允许管理员选择入群欢迎频道。

#### Scenario: 选择频道

- **WHEN** 管理员打开服务器设置概览
- **THEN** 可选择关闭或前 6 个文字频道

#### Scenario: 保存

- **WHEN** 选择变化
- **THEN** 立即保存；失败回滚并提示

#### Scenario: 旧快照

- **WHEN** 载入不含该字段的旧快照
- **THEN** 默认关闭

### Requirement: 欢迎语模板编辑

客户端 SHALL 允许管理员编辑欢迎语模板。

#### Scenario: 预填

- **WHEN** 打开服务器设置
- **THEN** 模板输入框显示当前模板

#### Scenario: 保存

- **WHEN** 点击保存
- **THEN** 客户端提交模板并显示失败回滚提示

#### Scenario: 占位提示

- **WHEN** 输入框为空
- **THEN** 显示支持 `{user}` 与 `{server}` 的占位提示

### Requirement: 欢迎语预览

客户端 SHALL 在编辑欢迎语模板时显示最终文案预览。

#### Scenario: 占位替换

- **WHEN** 模板包含 `{user}` 或 `{server}`
- **THEN** 预览替换为「你」与当前服务器名

#### Scenario: 空模板

- **WHEN** 模板为空
- **THEN** 预览显示默认欢迎语

#### Scenario: 即时刷新

- **WHEN** 输入发生变化
- **THEN** 预览立即更新

#### Scenario: 英文界面

- **WHEN** 语言为英文且模板为空
- **THEN** 预览显示英文默认文案

### Requirement: 成员增长卡片

客户端 SHALL 在服务器设置「增长」页展示成员增长。

#### Scenario: 指标

- **WHEN** 卡片加载完成
- **THEN** 显示加入、离开与净增

#### Scenario: 趋势

- **WHEN** 有每日数据
- **THEN** 显示最近每日加入柱状

#### Scenario: 来源

- **WHEN** 有加入来源
- **THEN** 显示来源与数量 Top 5

#### Scenario: 空状态

- **WHEN** 没有成员变动
- **THEN** 显示「暂无成员变动记录。」

#### Scenario: 日期切换

- **WHEN** 切换 7/30/90 天
- **THEN** 重新拉取统计

### Requirement: 成员增长 CSV 导出

客户端 SHALL 允许导出成员增长统计。

#### Scenario: 导出内容

- **WHEN** 用户点击「导出 CSV」并选择保存位置
- **THEN** 生成含总计、每日与来源的 CSV

#### Scenario: 日期范围

- **WHEN** 当前选择 7/30/90 天
- **THEN** 导出对应范围的数据

#### Scenario: 无数据

- **WHEN** 尚无统计
- **THEN** 提示暂无可导出内容

#### Scenario: 转义

- **WHEN** 来源或日期包含逗号/引号/换行
- **THEN** 按 CSV 规则转义

### Requirement: 成员增长来源筛选

客户端 SHALL 支持点击来源行钻取。

#### Scenario: 点击来源

- **WHEN** 用户点击来源行
- **THEN** 应用来源筛选并重新加载统计

#### Scenario: 筛选提示

- **WHEN** 已应用来源筛选
- **THEN** 显示「筛选: 来源 ×」Chip

#### Scenario: 清除

- **WHEN** 点击筛选 Chip
- **THEN** 清除来源并恢复全部统计

### Requirement: 活动通知筛选

客户端 SHALL 在收件箱单独展示和筛选活动通知。

#### Scenario: 类型

- **WHEN** 收到 `event` 通知
- **THEN** 显示日历图标与「活动」标签

#### Scenario: 筛选

- **WHEN** 用户选择「活动」筛选
- **THEN** 只显示活动通知

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 活动与其它通知类型标签显示英文

### Requirement: 成员名单导出

客户端 SHALL 允许导出服务器成员名单。

#### Scenario: 导出

- **WHEN** 管理员点击「导出 CSV」并选择保存位置
- **THEN** 生成当前筛选结果的成员 CSV

#### Scenario: 筛选联动

- **WHEN** 存在搜索或角色筛选
- **THEN** 只导出匹配成员

#### Scenario: 字段

- **WHEN** 生成 CSV
- **THEN** 包含身份名、展示名、昵称、角色、在线、禁言原因与加入分钟

#### Scenario: 转义

- **WHEN** 昵称或禁言原因包含逗号、引号或换行
- **THEN** 按 CSV 规则转义

#### Scenario: 空结果

- **WHEN** 当前筛选没有成员
- **THEN** 提示暂无可导出成员

### Requirement: 成员最近加入排序

客户端 SHALL 支持按最近加入查看成员。

#### Scenario: 切换排序

- **WHEN** 管理员选择「最近加入」
- **THEN** 成员按加入顺序倒序排列

#### Scenario: 组合筛选

- **WHEN** 同时存在搜索或角色筛选
- **THEN** 在筛选结果上应用排序

#### Scenario: 默认排序

- **WHEN** 选择「默认排序」
- **THEN** 恢复原有顺序

#### Scenario: 旧快照

- **WHEN** 快照缺少加入顺序字段
- **THEN** 默认按 0 处理，不报错

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 排序标签显示英文

### Requirement: 成员加入信息展示

客户端 SHALL 使用服务端加入元数据显示成员加入时间与排序。

#### Scenario: 加入时间

- **WHEN** 展示成员
- **THEN** 使用真实加入分钟数生成标签

#### Scenario: 最近加入

- **WHEN** 选择最近加入排序
- **THEN** 按服务端加入顺序倒序排列

#### Scenario: 旧数据

- **WHEN** 成员缺少字段
- **THEN** 默认分钟与顺序为 0，不报错

### Requirement: 成员加入时长筛选

客户端 SHALL 支持按加入时长筛选成员。

#### Scenario: 新成员

- **WHEN** 选择「新成员（7 天）」
- **THEN** 只显示近 7 天加入的成员

#### Scenario: 老成员

- **WHEN** 选择「老成员（30 天）」
- **THEN** 只显示加入超过 30 天的成员

#### Scenario: 计数

- **WHEN** 显示筛选
- **THEN** 每个筛选显示实时人数

#### Scenario: 导出

- **WHEN** 应用加入时长筛选
- **THEN** CSV 只导出匹配成员

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 筛选标签显示英文

### Requirement: 客户端干净构建

客户端默认构建 SHALL 不产生编译告警。

#### Scenario: cargo check

- **WHEN** 运行默认 `cargo check`
- **THEN** 不输出 `warning:` 条目

#### Scenario: 功能构建

- **WHEN** 运行 `scripts/build-voice.sh`
- **THEN** 构建成功且不因清理引入错误

#### Scenario: 行为

- **WHEN** 清理未使用代码
- **THEN** 既有功能与测试行为不变

#### Scenario: 特性专用代码

- **WHEN** 函数仅在语音特性或测试中使用
- **THEN** 仅在对应条件外允许 dead_code

### Requirement: CI 零告警门禁

CI SHALL 阻止客户端新增编译告警。

#### Scenario: 普通构建

- **WHEN** cargo check 产生 discord-gpui 告警
- **THEN** 检查脚本返回非零

#### Scenario: 测试目标

- **WHEN** cargo test --no-run 产生告警
- **THEN** 检查脚本返回非零

#### Scenario: 依赖告警

- **WHEN** 依赖 crate 产生告警
- **THEN** 不影响本项目检查结果

#### Scenario: 干净构建

- **WHEN** 没有本项目告警
- **THEN** 脚本输出 `cargo warnings: none` 并返回 0

### Requirement: 自动角色设置

客户端 SHALL 允许管理员配置入群自动角色。

#### Scenario: 多选

- **WHEN** 打开服务器设置概览
- **THEN** 显示当前服务器非 @everyone 角色 Chip

#### Scenario: 切换

- **WHEN** 点击角色 Chip
- **THEN** 立即保存完整角色数组

#### Scenario: 失败

- **WHEN** 保存失败
- **THEN** 回滚并提示

#### Scenario: 旧快照

- **WHEN** 服务器缺少字段
- **THEN** 默认为空

### Requirement: 入群设置预览

客户端 SHALL 在服务器概览展示入群流程摘要。

#### Scenario: 自动角色

- **WHEN** 已配置入群角色
- **THEN** 摘要显示角色名称列表

#### Scenario: 欢迎频道

- **WHEN** 已配置欢迎频道
- **THEN** 摘要显示频道名

#### Scenario: 未配置

- **WHEN** 角色或频道未配置
- **THEN** 显示「未配置」

#### Scenario: 通知开关

- **WHEN** 新成员通知开启或关闭
- **THEN** 摘要显示对应状态

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 摘要使用英文

### Requirement: 自我角色入口

客户端 SHALL 提供管理员配置与成员领取自我角色的入口。

#### Scenario: 管理员配置

- **WHEN** 打开服务器设置概览
- **THEN** 可多选可自我分配角色

#### Scenario: 成员领取

- **WHEN** 打开服务器菜单
- **THEN** 显示自我角色 Chip 与已领取状态

#### Scenario: 切换

- **WHEN** 点击角色 Chip
- **THEN** 调用接口并刷新状态

#### Scenario: 失败

- **WHEN** 配置保存失败
- **THEN** 回滚并提示

### Requirement: 审计日志搜索

客户端 SHALL 支持按关键词搜索审计日志。

#### Scenario: 匹配字段

- **WHEN** 输入关键词
- **THEN** 操作者、动作或详情包含关键词的日志被保留

#### Scenario: 大小写

- **WHEN** 关键词大小写与日志不同
- **THEN** 仍能匹配

#### Scenario: 组合筛选

- **WHEN** 已选择类别
- **THEN** 搜索在类别结果内继续过滤

#### Scenario: 导出

- **WHEN** 应用搜索后导出
- **THEN** CSV 只包含匹配日志

### Requirement: 审计真实时间

客户端 SHALL 使用服务端创建时间展示审计日志。

#### Scenario: 在线日志

- **WHEN** 审计条目包含创建时间
- **THEN** 显示 `MM-DD HH:MM`

#### Scenario: 本地演示

- **WHEN** 条目没有创建时间
- **THEN** 回退序号相对时间

#### Scenario: 导出

- **WHEN** 导出审计 CSV
- **THEN** 包含时间列

#### Scenario: 时区原样

- **WHEN** 服务端返回 ISO 时间
- **THEN** 客户端不做时区换算，直接截取展示

### Requirement: 审计时间范围筛选

客户端 SHALL 支持按时间范围筛选审计日志。

#### Scenario: 24 小时

- **WHEN** 选择「24 小时」
- **THEN** 只显示近 24 小时日志

#### Scenario: 7/30 天

- **WHEN** 选择对应档位
- **THEN** 使用对应分钟阈值过滤

#### Scenario: 组合筛选

- **WHEN** 已选择类别或输入关键词
- **THEN** 时间范围在其基础上继续过滤

#### Scenario: 导出

- **WHEN** 应用时间范围后导出
- **THEN** CSV 只包含匹配日志

### Requirement: 审计加载更多

客户端 SHALL 支持继续加载更早的审计日志。

#### Scenario: 按钮

- **WHEN** 还有更早日志
- **THEN** 审计页显示「加载更多」

#### Scenario: 追加

- **WHEN** 加载成功
- **THEN** 更早日志前插且不重复

#### Scenario: 末页

- **WHEN** 接口返回 `has_more=false`
- **THEN** 隐藏加载更多

#### Scenario: 清空

- **WHEN** 清空日志
- **THEN** 隐藏加载更多

### Requirement: 审计按成员筛选

客户端 SHALL 支持按操作者筛选审计日志。

#### Scenario: 点击成员

- **WHEN** 点击日志中的操作者
- **THEN** 只显示该操作者的审计记录

#### Scenario: 清除

- **WHEN** 点击筛选 Chip
- **THEN** 恢复全部操作者

#### Scenario: 组合筛选

- **WHEN** 同时使用类别、时间或关键词
- **THEN** 所有条件叠加生效

#### Scenario: 切换服务器

- **WHEN** 切换服务器
- **THEN** 清空操作者筛选与关键词

### Requirement: 审计清理入口

客户端 SHALL 提供按时间清理审计日志的入口。

#### Scenario: 清理 30 天

- **WHEN** 点击「清理 30 天前」
- **THEN** 调用接口并刷新审计列表

#### Scenario: 失败

- **WHEN** 清理失败
- **THEN** 显示错误提示

#### Scenario: 离线

- **WHEN** 离线演示
- **THEN** 本地移除超期条目

### Requirement: 资料卡加入时间

客户端 SHALL 在成员资料卡显示加入服务器时长。

#### Scenario: 成员

- **WHEN** 打开当前服务器成员资料卡
- **THEN** 显示加入时长

#### Scenario: 非成员

- **WHEN** 目标不是当前服务器成员
- **THEN** 不显示加入时长

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 显示英文加入时长

### Requirement: 资料卡复制用户 ID

客户端 SHALL 允许从资料卡复制用户 ID。

#### Scenario: 有 ID

- **WHEN** 打开可解析 ID 的资料卡
- **THEN** 显示「复制 ID」

#### Scenario: 复制

- **WHEN** 点击复制
- **THEN** 用户 ID 写入剪贴板

#### Scenario: 无 ID

- **WHEN** 无法解析用户 ID
- **THEN** 不显示复制入口

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 显示 `Copy ID`

### Requirement: 资料卡全部角色

客户端 SHALL 在资料卡展示成员全部角色。

#### Scenario: 多角色

- **WHEN** 成员拥有多个角色
- **THEN** 资料卡显示全部角色 Chip

#### Scenario: 无角色

- **WHEN** 成员没有额外角色
- **THEN** 回退显示「成员」

#### Scenario: 旧快照

- **WHEN** 快照缺少角色列表
- **THEN** 使用主角色或「成员」

#### Scenario: 资料卡

- **WHEN** 打开成员资料卡
- **THEN** 角色 Chip 可换行布局

### Requirement: 资料卡角色样式

客户端 SHALL 使用角色定义颜色与图标展示资料卡角色。

#### Scenario: 已定义角色

- **WHEN** 角色存在于服务器角色表
- **THEN** Chip 使用该角色颜色

#### Scenario: 角色图标

- **WHEN** 角色有图标
- **THEN** Chip 显示图标与名称

#### Scenario: 未定义角色

- **WHEN** 找不到角色定义
- **THEN** 使用默认次要色与纯名称

### Requirement: 资料卡角色钻取

客户端 SHALL 允许从资料卡角色直接查看该角色成员。

#### Scenario: 点击角色

- **WHEN** 点击资料卡角色 Chip
- **THEN** 打开服务器设置成员页并应用角色筛选

#### Scenario: 视图切换

- **WHEN** 钻取完成
- **THEN** 资料卡关闭并处于服务器视图

#### Scenario: 角色不存在

- **WHEN** 角色筛选无成员
- **THEN** 成员页显示空状态

#### Scenario: 现有功能

- **WHEN** 进入成员页后
- **THEN** 搜索、排序与导出仍可用

### Requirement: 服务器图标展示与上传

客户端 SHALL 展示上传的服务器图标并允许管理员更换。

#### Scenario: 服务器栏

- **WHEN** 服务器有图标
- **THEN** 服务器栏渲染图片，加载中显示徽标占位

#### Scenario: 设置预览

- **WHEN** 打开服务器概览
- **THEN** 预览当前图标或徽标

#### Scenario: 上传

- **WHEN** 管理员选择图片
- **THEN** 上传并设置图标

#### Scenario: 移除

- **WHEN** 管理员点击移除
- **THEN** 恢复首字符徽标

#### Scenario: 离线

- **WHEN** 客户端离线
- **THEN** 提示无法上传图标

### Requirement: 发现页服务器图标

客户端 SHALL 在发现页展示服务器上传图标。

#### Scenario: 网格卡片

- **WHEN** 服务器有图标
- **THEN** 卡片显示图标

#### Scenario: 推荐行

- **WHEN** 服务器有图标
- **THEN** 推荐行显示图标

#### Scenario: 详情

- **WHEN** 打开服务器详情
- **THEN** 标题区显示图标

#### Scenario: 加载中

- **WHEN** 图片尚未加载
- **THEN** 显示首字符徽标占位

#### Scenario: 无图标

- **WHEN** 服务器未上传图标
- **THEN** 显示徽标

### Requirement: 统一服务器图标

客户端 SHALL 通过统一组件渲染服务器图标。

#### Scenario: 有图标

- **WHEN** 服务器有上传图标
- **THEN** 所有入口显示同一图片

#### Scenario: 加载中

- **WHEN** 图片尚未缓存
- **THEN** 显示首字符徽标占位

#### Scenario: 尺寸

- **WHEN** 不同入口使用不同尺寸
- **THEN** 圆角、裁切与字号按比例统一

#### Scenario: 服务器菜单

- **WHEN** 打开服务器菜单
- **THEN** 头部显示服务器图标

### Requirement: 论坛标签筛选

客户端 SHALL 支持按标签筛选论坛帖子。

#### Scenario: 选择标签

- **WHEN** 点击标签 Chip
- **THEN** 只显示含该标签的帖子

#### Scenario: 全部

- **WHEN** 点击「全部」
- **THEN** 清除标签筛选

#### Scenario: 组合筛选

- **WHEN** 同时使用搜索与排序
- **THEN** 标签筛选叠加生效

#### Scenario: 标签来源

- **WHEN** 频道没有标签
- **THEN** 只显示「全部」

### Requirement: 历史记录 CSV 导出

客户端 SHALL 支持导出通话与语音频道记录。

#### Scenario: 通话记录

- **WHEN** 点击通话记录「导出 CSV」
- **THEN** 生成含类型、方向、结果、时长与时间的 CSV

#### Scenario: 语音记录

- **WHEN** 点击语音记录「导出 CSV」
- **THEN** 生成含服务器、频道、加入时间与时长的 CSV

#### Scenario: 空数据

- **WHEN** 没有记录
- **THEN** 提示暂无可导出内容

#### Scenario: 转义

- **WHEN** 名称包含逗号、引号或换行
- **THEN** 按 CSV 规则转义

#### Scenario: 提示

- **WHEN** 导出成功或失败
- **THEN** 面板内显示路径或错误

### Requirement: 通话记录时间筛选

客户端 SHALL 支持按时间范围筛选通话记录。

#### Scenario: 今天

- **WHEN** 选择「今天」
- **THEN** 只显示近 24 小时记录

#### Scenario: 7/30 天

- **WHEN** 选择对应档位
- **THEN** 使用对应秒阈值过滤

#### Scenario: 全部

- **WHEN** 选择「全部」
- **THEN** 显示所有本地记录

#### Scenario: 导出

- **WHEN** 应用时间范围后导出
- **THEN** CSV 只包含匹配记录

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 筛选标签显示英文

### Requirement: 语音记录时间筛选

客户端 SHALL 支持按时间范围筛选语音记录。

#### Scenario: 今天

- **WHEN** 选择「今天」
- **THEN** 只显示近 24 小时加入记录

#### Scenario: 7/30 天

- **WHEN** 选择对应档位
- **THEN** 使用对应秒阈值

#### Scenario: 进行中

- **WHEN** 当前仍在语音频道
- **THEN** 进行中记录始终显示

#### Scenario: 导出

- **WHEN** 应用时间范围后导出
- **THEN** CSV 只包含匹配历史

### Requirement: 通话记录搜索

客户端 SHALL 支持按名称搜索通话记录。

#### Scenario: 搜索

- **WHEN** 输入好友或群组名称
- **THEN** 只显示名称包含关键词的记录

#### Scenario: 大小写

- **WHEN** 关键词大小写不同
- **THEN** 仍能匹配

#### Scenario: 组合筛选

- **WHEN** 已选择时间范围
- **THEN** 搜索在时间结果内继续过滤

#### Scenario: 导出

- **WHEN** 应用搜索后导出
- **THEN** CSV 只包含匹配记录

### Requirement: 语音记录范围

客户端 SHALL 支持查看当前频道或全部频道语音记录。

#### Scenario: 当前频道

- **WHEN** 选择「当前频道」
- **THEN** 只显示当前服务器/频道记录

#### Scenario: 全部频道

- **WHEN** 选择「全部频道」
- **THEN** 显示所有服务器/频道记录并按时间倒序

#### Scenario: 时间筛选

- **WHEN** 已选择时间范围
- **THEN** 在范围结果内继续过滤

#### Scenario: 进行中

- **WHEN** 当前正在语音频道
- **THEN** 进行中条目仍只显示当前频道

### Requirement: 语音记录搜索

客户端 SHALL 支持按服务器或频道搜索语音记录。

#### Scenario: 搜索

- **WHEN** 输入服务器或频道名称
- **THEN** 只显示匹配记录

#### Scenario: 大小写

- **WHEN** 关键词大小写不同
- **THEN** 仍能匹配

#### Scenario: 组合筛选

- **WHEN** 已选择范围与时间
- **THEN** 搜索在结果内继续过滤

#### Scenario: 导出

- **WHEN** 应用搜索后导出
- **THEN** CSV 只包含匹配记录

### Requirement: 服务器设置搜索

客户端 SHALL 允许搜索服务器设置分类。

#### Scenario: 中文匹配

- **WHEN** 输入中文分类关键词
- **THEN** 只显示匹配分类

#### Scenario: 英文匹配

- **WHEN** 语言为英文且输入英文关键词
- **THEN** 匹配英文分类名

#### Scenario: 无匹配

- **WHEN** 没有分类匹配
- **THEN** 显示「没有匹配的设置」

#### Scenario: 清空

- **WHEN** 清空搜索
- **THEN** 恢复全部分类

### Requirement: 用户设置搜索

客户端 SHALL 允许搜索用户设置分类。

#### Scenario: 匹配

- **WHEN** 输入当前语言分类关键词
- **THEN** 只显示匹配分类

#### Scenario: 无匹配

- **WHEN** 没有分类匹配
- **THEN** 显示「没有匹配的设置」

#### Scenario: 清空

- **WHEN** 清空搜索
- **THEN** 恢复全部分类

#### Scenario: 管理员分类

- **WHEN** 非管理员查看
- **THEN** 管理员分类仍被隐藏

### Requirement: 设置最近访问

客户端 SHALL 展示最近访问的设置分类。

#### Scenario: 记录

- **WHEN** 打开设置分类
- **THEN** 该分类进入最近访问队首

#### Scenario: 去重

- **WHEN** 重复访问已有分类
- **THEN** 不产生重复项

#### Scenario: 上限

- **WHEN** 访问超过 4 个分类
- **THEN** 只保留最近 4 个

#### Scenario: 跳转

- **WHEN** 点击最近访问 Chip
- **THEN** 切换到对应分类

### Requirement: 设置最近访问持久化

客户端 SHALL 在重启后保留最近访问的设置分类。

#### Scenario: 保存

- **WHEN** 退出或自动保存快照
- **THEN** 最近访问列表写入快照

#### Scenario: 恢复

- **WHEN** 重新启动
- **THEN** 恢复最近访问并截断为 4 个

#### Scenario: 旧快照

- **WHEN** 快照缺少字段
- **THEN** 使用空列表，不报错

### Requirement: 服务器横幅展示

客户端 SHALL 展示并管理服务器横幅。

#### Scenario: 概览预览

- **WHEN** 打开服务器概览
- **THEN** 显示横幅或占位

#### Scenario: 上传

- **WHEN** 管理员选择图片
- **THEN** 上传并刷新预览

#### Scenario: 移除

- **WHEN** 管理员点击移除
- **THEN** 恢复占位

#### Scenario: 发现页

- **WHEN** 服务器详情有横幅
- **THEN** 顶部显示横幅

### Requirement: 邀请弹层横幅

客户端 SHALL 在邀请弹层展示服务器横幅。

#### Scenario: 有横幅

- **WHEN** 服务器已上传横幅
- **THEN** 邀请弹层标题下显示横幅

#### Scenario: 无横幅

- **WHEN** 服务器没有横幅
- **THEN** 不显示横幅且不占位

#### Scenario: 加载中

- **WHEN** 图片尚未缓存
- **THEN** 不显示占位图

#### Scenario: 原弹层

- **WHEN** 其它弹层使用通用 dialog
- **THEN** 布局与行为不变

### Requirement: 欢迎屏幕横幅

客户端 SHALL 在服务器欢迎屏幕展示横幅与上传图标。

#### Scenario: 有横幅

- **WHEN** 服务器已上传横幅
- **THEN** 欢迎屏幕顶部显示横幅

#### Scenario: 有图标

- **WHEN** 服务器已上传图标
- **THEN** 头部显示图标

#### Scenario: 无图

- **WHEN** 没有横幅或图标
- **THEN** 保持原占位布局

### Requirement: 书签 CSV 导出

客户端 SHALL 支持导出消息书签。

#### Scenario: 导出

- **WHEN** 点击书签面板「导出 CSV」
- **THEN** 生成当前筛选书签的 CSV

#### Scenario: 搜索

- **WHEN** 已有搜索关键词
- **THEN** 只导出匹配书签

#### Scenario: 空数据

- **WHEN** 没有书签
- **THEN** 提示没有可导出内容

#### Scenario: 转义

- **WHEN** 正文含逗号、引号或换行
- **THEN** 按 CSV 规则转义

### Requirement: 书签筛选

客户端 SHALL 支持按来源与保存时间筛选书签。

#### Scenario: 频道/私信

- **WHEN** 选择频道或私信
- **THEN** 只显示对应来源书签

#### Scenario: 时间

- **WHEN** 选择 7 天或 30 天
- **THEN** 只显示该时间内保存的书签

#### Scenario: 搜索叠加

- **WHEN** 同时输入搜索词
- **THEN** 在筛选结果内继续搜索

#### Scenario: 导出

- **WHEN** 应用筛选后导出
- **THEN** CSV 只包含匹配书签

### Requirement: 书签按作者筛选

客户端 SHALL 支持按作者筛选书签。

#### Scenario: 点击作者

- **WHEN** 点击书签作者
- **THEN** 只显示该作者的书签

#### Scenario: 清除

- **WHEN** 点击筛选 Chip
- **THEN** 恢复全部作者

#### Scenario: 组合筛选

- **WHEN** 同时使用搜索、来源或时间
- **THEN** 所有条件叠加

### Requirement: 目标平台验收工具

项目 SHALL 提供 Windows/Linux 实机验收脚本与清单。

#### Scenario: 自动化检查

- **WHEN** 在目标平台运行冒烟脚本
- **THEN** 检查产物、媒体工具、配置目录与后端健康

#### Scenario: 缺失依赖

- **WHEN** ffmpeg/ffplay 缺失
- **THEN** 输出告警但不阻断环境检查

#### Scenario: 人工验收

- **WHEN** 按清单执行
- **THEN** 覆盖音视频、通知与更新等无法自动判定的项目

#### Scenario: 结果记录

- **WHEN** 验收完成
- **THEN** 记录平台、产物哈希、失败项与日志

### Requirement: 审计动作拆分

客户端 SHALL 从服务端详情中拆出动作与补充内容。

#### Scenario: 有分隔符

- **WHEN** detail 为「更新了名称 / 旧 → 新」
- **THEN** action 为「更新了名称」，detail 为「旧 → 新」

#### Scenario: 无分隔符

- **WHEN** detail 只有一句
- **THEN** action 为该句，detail 为空

#### Scenario: 搜索

- **WHEN** 搜索动作关键词
- **THEN** 能匹配拆分后的 action

### Requirement: 审计目标搜索

客户端 SHALL 保存审计目标并支持搜索。

#### Scenario: 保存

- **WHEN** 接收审计条目
- **THEN** 保存 target 字段

#### Scenario: 搜索

- **WHEN** 搜索目标 ID
- **THEN** 匹配 target

### Requirement: 审计目标展示与筛选

客户端 SHALL 展示审计目标并支持钻取。

#### Scenario: 角色目标

- **WHEN** 审计目标为角色 ID
- **THEN** 显示角色名

#### Scenario: 成员/频道目标

- **WHEN** 目标可解析
- **THEN** 显示成员名或频道名

#### Scenario: 未知目标

- **WHEN** 无法解析
- **THEN** 显示原始 ID

#### Scenario: 筛选

- **WHEN** 点击目标或目标 Chip
- **THEN** 应用/清除目标筛选

#### Scenario: 组合

- **WHEN** 同时使用类别、成员、时间或搜索
- **THEN** 所有条件叠加

### Requirement: 审计目标跳转

客户端 SHALL 允许从审计目标跳转到对应对象。

#### Scenario: 角色

- **WHEN** 点击角色目标「打开」
- **THEN** 打开服务器角色页并选中该角色

#### Scenario: 成员

- **WHEN** 点击成员目标「打开」
- **THEN** 打开成员页并搜索该成员

#### Scenario: 频道

- **WHEN** 点击频道目标「打开」
- **THEN** 切换到该频道

#### Scenario: 无法解析

- **WHEN** 目标找不到对应对象
- **THEN** 回退为目标筛选

### Requirement: 发现页收藏

客户端 SHALL 允许收藏发现页服务器。

#### Scenario: 收藏

- **WHEN** 点击卡片星标
- **THEN** 服务器加入收藏并显示填充星标

#### Scenario: 取消

- **WHEN** 再次点击星标
- **THEN** 从收藏移除

#### Scenario: 筛选

- **WHEN** 启用「收藏」筛选
- **THEN** 只显示收藏服务器

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 恢复收藏列表

### Requirement: 收藏同步客户端

客户端 SHALL 在线同步发现页收藏并保留离线回退。

#### Scenario: 打开发现页

- **WHEN** 在线进入发现页
- **THEN** 拉取服务端收藏并更新本地

#### Scenario: 切换

- **WHEN** 点击星标
- **THEN** 本地立即更新并异步同步服务端

#### Scenario: 失败

- **WHEN** 同步失败
- **THEN** 回滚本地状态并提示

#### Scenario: 离线

- **WHEN** 离线
- **THEN** 仅更新本地快照

### Requirement: 翻译目标语言

客户端 SHALL 允许选择消息翻译目标语言。

#### Scenario: 跟随界面

- **WHEN** 目标为空
- **THEN** 使用当前界面语言对应的 zh/en

#### Scenario: 指定语言

- **WHEN** 选择中文、English、日本語等
- **THEN** 翻译请求携带该代码

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 恢复上次目标语言

#### Scenario: 导出偏好

- **WHEN** 导出偏好
- **THEN** 包含 translation_target

### Requirement: 翻译目标跨设备

客户端 SHALL 从服务端同步翻译目标语言。

#### Scenario: 打开设置

- **WHEN** 打开语言设置
- **THEN** 拉取服务端值并更新本地

#### Scenario: 修改

- **WHEN** 选择目标语言
- **THEN** 本地立即更新并异步 PATCH

#### Scenario: 失败

- **WHEN** PATCH 失败
- **THEN** 保留本地值并显示提示

### Requirement: 自动中英翻译

客户端 SHALL 在目标为 auto 时按消息语言选择翻译方向。

#### Scenario: 中文消息

- **WHEN** 消息包含中日韩统一表意文字
- **THEN** 翻译目标为 en

#### Scenario: 非中文消息

- **WHEN** 消息不含上述字符
- **THEN** 翻译目标为 zh

#### Scenario: 设置

- **WHEN** 打开语言设置
- **THEN** 可选择「自动（中↔英）」

### Requirement: 翻译隐藏原文

客户端 SHALL 支持翻译时隐藏原文。

#### Scenario: 开启

- **WHEN** 消息已有译文且开关开启
- **THEN** 只显示译文

#### Scenario: 关闭

- **WHEN** 开关关闭
- **THEN** 显示原文与译文

#### Scenario: 未翻译

- **WHEN** 消息没有译文
- **THEN** 始终显示原文

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 恢复开关状态

### Requirement: 隐藏原文跨设备

客户端 SHALL 同步翻译隐藏原文开关。

#### Scenario: 打开设置

- **WHEN** 打开语言设置
- **THEN** 同时恢复目标与开关

#### Scenario: 切换

- **WHEN** 修改开关
- **THEN** 本地立即更新并 PATCH

#### Scenario: 失败

- **WHEN** PATCH 失败
- **THEN** 保留本地状态并提示

### Requirement: 翻译偏好重置

客户端 SHALL 支持一键重置翻译偏好。

#### Scenario: 重置

- **WHEN** 点击「重置翻译偏好」
- **THEN** 目标恢复跟随界面且隐藏原文关闭

#### Scenario: 同步

- **WHEN** 在线重置
- **THEN** 服务端翻译偏好同步更新

#### Scenario: 失败

- **WHEN** 同步失败
- **THEN** 保留本地默认并提示

### Requirement: 服务器文件夹分组

客户端 SHALL 在服务器栏按文件夹分组展示服务器。

#### Scenario: 分组渲染

- **WHEN** 服务器属于文件夹
- **THEN** 文件夹内展示其成员，未分组服务器保持原位置

#### Scenario: 折叠

- **WHEN** 点击文件夹标题
- **THEN** 折叠或展开并同步状态

#### Scenario: 设置页

- **WHEN** 打开「服务器文件夹」
- **THEN** 可新建、重命名、删除文件夹并切换成员

#### Scenario: 互斥

- **WHEN** 把服务器加入另一个文件夹
- **THEN** 自动从原文件夹移除

#### Scenario: 离线

- **WHEN** 无法连接服务端
- **THEN** 使用本地快照并允许本地修改

#### Scenario: 同步失败

- **WHEN** 文件夹修改失败
- **THEN** 回滚本地状态并提示

### Requirement: 文件夹与成员排序

客户端 SHALL 支持调整文件夹顺序和文件夹内服务器顺序。

#### Scenario: 文件夹上移下移

- **WHEN** 点击文件夹的上移或下移
- **THEN** 顺序立即更新并同步服务端

#### Scenario: 成员排序

- **WHEN** 点击成员的上移或下移
- **THEN** 成员顺序与 server_ids 同步更新

#### Scenario: 移出与加入

- **WHEN** 点击移出或未加入服务器芯片
- **THEN** 成员移出原文件夹或追加到末尾

#### Scenario: 服务器栏

- **WHEN** 打开服务器栏
- **THEN** 文件夹按 position 排序，成员按保存顺序展示

#### Scenario: 同步失败

- **WHEN** 排序请求失败
- **THEN** 恢复排序前的本地状态并提示

### Requirement: 服务器菜单文件夹快捷切换

客户端 SHALL 在服务器菜单中提供文件夹快捷切换。

#### Scenario: 查看归属

- **WHEN** 打开服务器菜单
- **THEN** 当前服务器所属文件夹高亮，未分组时「未分组」高亮

#### Scenario: 移动到文件夹

- **WHEN** 点击某个文件夹芯片
- **THEN** 当前服务器立即加入该文件夹

#### Scenario: 移出

- **WHEN** 点击「未分组」
- **THEN** 当前服务器移出所在文件夹

#### Scenario: 没有文件夹

- **WHEN** 还没有创建文件夹
- **THEN** 菜单显示创建提示

#### Scenario: 同步失败

- **WHEN** 移动请求失败
- **THEN** 恢复原归属并在菜单内提示

### Requirement: 服务器栏未读角标

客户端 SHALL 在服务器栏展示未读提示。

#### Scenario: 服务器未读

- **WHEN** 服务器下有未读频道
- **THEN** 图标右下角显示未读总数

#### Scenario: 静音服务器

- **WHEN** 服务器默认通知级别为「无」
- **THEN** 角标使用灰色

#### Scenario: 收起文件夹

- **WHEN** 文件夹收起且成员有未读
- **THEN** 文件夹图标显示聚合未读数

#### Scenario: 成员全部静音

- **WHEN** 收起文件夹内所有服务器都静音
- **THEN** 聚合角标使用灰色

#### Scenario: 展开文件夹

- **WHEN** 文件夹展开
- **THEN** 不显示聚合角标，成员图标各自显示未读

### Requirement: 文件夹多端实时同步

客户端 SHALL 在收到 `SERVER_FOLDERS_UPDATE` 后刷新文件夹。

#### Scenario: 其它设备修改

- **WHEN** 另一台设备创建、移动、折叠或删除文件夹
- **THEN** 本机无需重启即更新服务器栏

#### Scenario: 发起设备

- **WHEN** 本机完成文件夹修改
- **THEN** 收到事件后重新拉取，与服务端最终状态一致

#### Scenario: 拉取失败

- **WHEN** 事件后的拉取失败
- **THEN** 保留当前本地文件夹状态

### Requirement: 服务器栏拖拽

客户端 SHALL 支持在服务器栏拖拽文件夹与服务器。

#### Scenario: 文件夹排序

- **WHEN** 把文件夹标题拖到另一个文件夹卡片
- **THEN** 文件夹移动到目标位置并同步顺序

#### Scenario: 服务器入组

- **WHEN** 把服务器图标拖到文件夹卡片
- **THEN** 服务器加入该文件夹并从原文件夹移出

#### Scenario: 原地放置

- **WHEN** 拖到当前位置
- **THEN** 不发送请求

#### Scenario: 点击不受影响

- **WHEN** 未发生拖动就点击服务器或文件夹
- **THEN** 保持原有切换/折叠行为

#### Scenario: 同步失败

- **WHEN** 排序或归组请求失败
- **THEN** 回滚本地状态并提示

### Requirement: 文件夹颜色选择与展示

客户端 SHALL 展示并允许修改文件夹颜色。

#### Scenario: 服务器栏

- **WHEN** 文件夹有颜色
- **THEN** 标题胶囊与卡片边框使用该颜色

#### Scenario: 选中

- **WHEN** 文件夹内有当前服务器
- **THEN** 卡片边框使用强调色

#### Scenario: 设置页

- **WHEN** 点击色板颜色
- **THEN** 立即更新并同步服务端

#### Scenario: 失败

- **WHEN** 颜色同步失败
- **THEN** 恢复原色并提示

#### Scenario: 旧快照

- **WHEN** 本地快照没有颜色
- **THEN** 使用默认颜色

### Requirement: 状态清除时长

客户端 SHALL 允许选择自定义状态自动清除时长。

#### Scenario: 选择

- **WHEN** 点击 30 分钟/1 小时/4 小时/24 小时/7 天/永不
- **THEN** 高亮所选并随保存提交

#### Scenario: 保留

- **WHEN** 未选择时长就保存
- **THEN** 保留当前过期时间

#### Scenario: 提示

- **WHEN** 当前状态有自动清除
- **THEN** 显示提示

#### Scenario: 到期

- **WHEN** 收到 `CUSTOM_STATUS_CLEARED`
- **THEN** 清空本人状态与过期标记

#### Scenario: 旧数据

- **WHEN** 旧快照/响应没有过期字段
- **THEN** 视为永久状态

### Requirement: 审核备注浮层

客户端 SHALL 在成员菜单提供审核备注入口。

#### Scenario: 打开

- **WHEN** 在服务器成员菜单点击「审核备注」
- **THEN** 拉取并展示该成员备注列表

#### Scenario: 添加

- **WHEN** 输入正文并点击添加或按 Enter
- **THEN** 提交并刷新列表

#### Scenario: 删除

- **WHEN** 备注允许删除且点击删除
- **THEN** 删除并刷新

#### Scenario: 失败

- **WHEN** 拉取或提交失败
- **THEN** 浮层内显示错误

#### Scenario: 离线

- **WHEN** 离线
- **THEN** 本地追加/删除备注用于演示

### Requirement: 审核备注搜索与复制

客户端 SHALL 支持筛选并复制审核备注。

#### Scenario: 搜索

- **WHEN** 输入关键词
- **THEN** 列表按正文或作者实时过滤

#### Scenario: 无匹配

- **WHEN** 没有匹配项
- **THEN** 显示无匹配提示

#### Scenario: 复制

- **WHEN** 点击「复制 CSV」
- **THEN** 当前筛选结果以 CSV 写入剪贴板

#### Scenario: 空结果

- **WHEN** 没有可复制备注
- **THEN** 显示提示且不写入空表头

### Requirement: 共享控件文案翻译

客户端 SHALL 在共享菜单与表单/按钮控件内部翻译静态文案。

#### Scenario: 右键菜单

- **WHEN** 界面语言为 English
- **THEN** 频道/服务器/成员菜单项显示英文

#### Scenario: 设置表单

- **WHEN** 界面语言为 English
- **THEN** 表单标题与提示显示英文

#### Scenario: 设置按钮

- **WHEN** 界面语言为 English
- **THEN** 保存/导出/退出等按钮显示英文

#### Scenario: 动态内容

- **WHEN** 菜单项是好友分组名等用户内容
- **THEN** 原样显示，不参与翻译

### Requirement: 自定义状态自定义分钟

客户端 SHALL 支持输入任意 1–10080 分钟的清除时长。

#### Scenario: 应用

- **WHEN** 输入有效分钟并点击「应用自定义」或按 Enter
- **THEN** 选择该时长并随保存提交

#### Scenario: 非法

- **WHEN** 输入为空、0、超过 10080 或非数字
- **THEN** 提示且不改变当前选择

#### Scenario: 高亮

- **WHEN** 当前选择不是预设值
- **THEN** 「应用自定义」高亮

#### Scenario: 清除状态

- **WHEN** 点击「清除状态」
- **THEN** 清空状态文本与过期时间并立即保存

### Requirement: 审核备注筛选

客户端 SHALL 提供作者与时间筛选。

#### Scenario: 作者

- **WHEN** 选择某作者或全部作者
- **THEN** 重新拉取对应结果

#### Scenario: 时间

- **WHEN** 选择 24 小时/7 天/30 天/全部时间
- **THEN** 重新拉取对应结果

#### Scenario: 搜索叠加

- **WHEN** 已选筛选并输入搜索词
- **THEN** 在结果上继续本地过滤

#### Scenario: 空结果

- **WHEN** 有筛选或搜索但无结果
- **THEN** 显示「没有匹配的备注」而非「暂无审核备注」

### Requirement: 设置页英文覆盖

客户端 SHALL 为设置页静态小标题、标签、说明与空状态提供英文文案。

#### Scenario: 小标题

- **WHEN** English 界面打开设置页
- **THEN** 分组与字段标签显示英文

#### Scenario: 说明

- **WHEN** 显示规则/权限/邀请/通知说明
- **THEN** 显示英文说明且保留占位符

#### Scenario: 空状态

- **WHEN** 列表为空
- **THEN** 空状态文案显示英文

#### Scenario: 用户内容

- **WHEN** 列表项是角色名、频道名等用户内容
- **THEN** 原样显示

### Requirement: 设置搜索关键词

客户端 SHALL 用标题与功能关键词搜索设置分类。

#### Scenario: 中文功能词

- **WHEN** 输入「免打扰」
- **THEN** 命中通知分类

#### Scenario: 英文功能词

- **WHEN** 输入 translate
- **THEN** 命中语言分类

#### Scenario: 跨语言

- **WHEN** English UI 输入中文关键词
- **THEN** 仍能命中对应分类

#### Scenario: 无匹配

- **WHEN** 输入不存在的词
- **THEN** 分类列表为空

#### Scenario: 空查询

- **WHEN** 清空搜索
- **THEN** 显示全部分类

### Requirement: 模板审核页

客户端 SHALL 为平台管理员提供模板举报处理页。

#### Scenario: 可见性

- **WHEN** 当前用户是平台管理员
- **THEN** 设置侧栏出现「模板审核」

#### Scenario: 非管理员

- **WHEN** 当前用户不是平台管理员
- **THEN** 侧栏不显示该分类；接口 403 时给出提示

#### Scenario: 列表

- **WHEN** 进入模板审核
- **THEN** 展示待处理举报的模板、举报人、时间、原因与说明

#### Scenario: 下架

- **WHEN** 点击「下架模板」
- **THEN** 调用 takedown 并刷新列表

#### Scenario: 驳回

- **WHEN** 点击「驳回」
- **THEN** 调用 reject 并刷新列表

### Requirement: 加入申请通知

客户端 SHALL 展示并跳转加入申请相关通知。

#### Scenario: 收件箱类型

- **WHEN** 收到 kind=join_request 通知
- **THEN** 显示「加入申请」类型与图标，并归入系统筛选

#### Scenario: 申请跳转

- **WHEN** 点击 target_kind=join_request 的通知
- **THEN** 切换到对应服务器并打开「加入申请」页

#### Scenario: 结果跳转

- **WHEN** 点击 target_kind=server 的通知
- **THEN** 切换到对应服务器

#### Scenario: 缺失服务器

- **WHEN** 目标服务器已不存在
- **THEN** 回退为好友/待处理视图

#### Scenario: 拒绝通知

- **WHEN** 管理员拒绝申请
- **THEN** 申请人收到「加入申请未通过」通知

### Requirement: 加入申请角标

客户端 SHALL 在服务器设置侧栏展示待处理加入申请数量。

#### Scenario: 打开设置

- **WHEN** 打开服务器设置
- **THEN** 拉取当前服务器待处理数量并显示角标

#### Scenario: 无申请

- **WHEN** 待处理数量为 0
- **THEN** 不显示角标

#### Scenario: 实时通知

- **WHEN** 收到当前服务器的新加入申请通知
- **THEN** 更新角标；若正在加入申请页则刷新列表

#### Scenario: 处理申请

- **WHEN** 通过或拒绝申请
- **THEN** 列表与角标数量同步更新

#### Scenario: 无权限

- **WHEN** 非管理员打开设置
- **THEN** 静默忽略 403，不影响其它设置页

### Requirement: 译文逐条查看原文

客户端 SHALL 在隐藏原文开启时允许逐条展开某条消息的原文。

#### Scenario: 展开

- **WHEN** 开启隐藏原文且点击某条译文的「查看原文」
- **THEN** 该条消息显示原文，按钮变为「收起原文」

#### Scenario: 收起

- **WHEN** 再次点击「收起原文」
- **THEN** 该条消息恢复只显示译文

#### Scenario: 互不影响

- **WHEN** 展开一条消息原文
- **THEN** 其它译文消息仍保持隐藏原文

#### Scenario: 全局关闭

- **WHEN** 隐藏原文开关关闭
- **THEN** 不显示查看原文按钮，原文与译文同时展示

#### Scenario: 未翻译

- **WHEN** 消息没有译文
- **THEN** 始终显示原文

### Requirement: 概览加入申请快捷入口

客户端 SHALL 在服务器概览展示待处理加入申请。

#### Scenario: 有待处理

- **WHEN** 当前服务器存在待处理申请
- **THEN** 显示数量、前几位申请人名称与「查看加入申请」

#### Scenario: 无待处理

- **WHEN** 当前服务器没有待处理申请
- **THEN** 显示空状态且不显示跳转按钮

#### Scenario: 跳转

- **WHEN** 点击「查看加入申请」
- **THEN** 打开服务器设置「加入申请」页

#### Scenario: 切换服务器

- **WHEN** 打开另一个服务器的设置
- **THEN** 不显示上一个服务器的申请列表

### Requirement: 批量展开收起原文

客户端 SHALL 支持批量展开或收起已加载译文消息的原文。

#### Scenario: 全部展开

- **WHEN** 点击「全部展开原文」
- **THEN** 已加载的译文消息全部显示原文

#### Scenario: 全部收起

- **WHEN** 点击「全部收起原文」
- **THEN** 所有已展开原文重新隐藏

#### Scenario: 新消息

- **WHEN** 全部展开后收到新译文消息
- **THEN** 新消息仍默认隐藏原文

#### Scenario: 范围

- **WHEN** 执行批量操作
- **THEN** 覆盖当前已加载的频道、私信与群组消息

### Requirement: 成员页导出审核备注

客户端 SHALL 在成员页提供批量导出审核备注。

#### Scenario: 导出

- **WHEN** 点击「导出审核备注」
- **THEN** 拉取全部备注并以 CSV 写入剪贴板

#### Scenario: 提示

- **WHEN** 导出成功
- **THEN** 显示已复制的备注条数

#### Scenario: 失败

- **WHEN** 离线、无权限或请求失败
- **THEN** 显示对应提示

### Requirement: 清理旧备注弹层

客户端 SHALL 在成员页提供清理旧备注入口。

#### Scenario: 打开

- **WHEN** 点击「清理旧备注」
- **THEN** 打开弹层并默认填入 30

#### Scenario: 提交

- **WHEN** 输入有效天数并点击清理或按 Enter
- **THEN** 调用清理接口并在成员页显示删除数量

#### Scenario: 非法输入

- **WHEN** 输入非数字或超出 1–3650
- **THEN** 提示且不关闭弹层

#### Scenario: 失败

- **WHEN** 无权限、离线或请求失败
- **THEN** 成员页显示对应提示

### Requirement: 审核备注归档交互

客户端 SHALL 在审核备注浮层支持按归档状态筛选，并归档或恢复备注。

#### Scenario: 作用域切换

- **WHEN** 打开审核备注浮层
- **THEN** 默认选择「未归档」，并展示「未归档」「已归档」「全部」筛选芯片

#### Scenario: 切换归档筛选

- **WHEN** 点击「已归档」或「全部」
- **THEN** 使用对应 `archived` 参数重新加载备注并更新当前芯片选中状态

#### Scenario: 归档或恢复备注

- **WHEN** 备注可管理且点击「归档」或「恢复」
- **THEN** 调用对应接口并在成功后刷新列表；失败显示错误提示

#### Scenario: 已归档标记

- **WHEN** 在当前列表中展示已归档备注
- **THEN** 备注行显示「已归档」标记，操作按钮显示为「恢复」

#### Scenario: 离线本地切换

- **WHEN** 离线演示模式归档或恢复备注
- **THEN** 直接修改本地状态并按当前作用域即时隐藏或显示，不发起网络请求

#### Scenario: 搜索与复制

- **WHEN** 在审核备注浮层搜索或复制 CSV
- **THEN** 仅针对当前作用域与搜索条件下可见的备注

### Requirement: 日程面板英文动态文案

客户端英文界面下日程面板 SHALL 完整显示英文静态与动态文案。

#### Scenario: 表单与按钮

- **WHEN** 英文界面打开活动创建/编辑表单与活动卡片
- **THEN** 开始时间/持续时间标签与报名/取消报名按钮显示英文

#### Scenario: 报名摘要

- **WHEN** 英文界面渲染已报名且本人发起的活动卡片
- **THEN** 报名摘要显示 `N attending · You're going · Hosted by you`；中文界面保持「N 人报名 · 你已报名 · 你发起」

### Requirement: 置顶消息搜索

客户端 SHALL 在置顶消息面板提供按作者或正文搜索置顶消息的过滤入口。

#### Scenario: 过滤置顶消息

- **WHEN** 用户在置顶消息面板的搜索框输入关键字
- **THEN** 只显示作者或正文包含该关键字（不区分大小写、忽略首尾空白）的置顶消息，取消置顶仍作用于对应消息

#### Scenario: 无匹配与清空

- **WHEN** 关键字没有匹配的置顶消息
- **THEN** 显示「没有匹配的置顶消息」；清空关键字后恢复显示当前会话全部置顶消息

### Requirement: 聊天列表滚动回调安全

客户端 SHALL 在聊天虚拟列表滚动回调中避免重入列表状态，防止 `RefCell` 重入 panic。

#### Scenario: 用户滚动聊天区

- **WHEN** 聊天列表收到滚动事件并触发滚动处理器
- **THEN** 处理器仅使用滚动事件提供的可见范围、总数与跟随状态判断是否在底部，不调用 `ListState` 的借用方法

#### Scenario: 滚动到底部

- **WHEN** 可见范围到达最后一条消息或列表处于跟随尾部状态
- **THEN** 视为位于底部并按原逻辑清除滚动记忆与标记当前会话已读
