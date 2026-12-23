# commercial-bots Specification

## Purpose

建立最小可用的机器人与集成体系：Bot 账号、Webhook、斜杠命令与应用令牌，让第三方可以安全接入服务器。

## Requirements

### Requirement: Bot 账号

系统 SHALL 支持创建 Bot 账号并授予服务器角色。Bot 的消息 MUST 标识来源，不可冒充普通用户。

#### Scenario: 创建 Bot

- **WHEN** 服务器管理员创建 Bot 并邀请入服
- **THEN** Bot 出现在成员列表并拥有指定角色

#### Scenario: Bot 发消息

- **WHEN** Bot 通过 API 发消息
- **THEN** 客户端显示 BOT 标记

### Requirement: Webhook

服务器 SHALL 支持创建 Webhook，外部系统向 Webhook URL POST 后 MUST 在指定频道产生消息。Webhook MUST 支持撤销与签名校验。

#### Scenario: 外部推送

- **WHEN** 向 Webhook 提交合法请求
- **THEN** 指定频道出现 Webhook 消息

#### Scenario: 撤销 Webhook

- **WHEN** 管理员撤销
- **THEN** 后续请求返回 404，不再产生消息

### Requirement: 斜杠命令

系统 SHALL 支持注册服务器级斜杠命令，客户端输入 `/` MUST 显示可用命令并回传执行结果。

#### Scenario: 执行命令

- **WHEN** 用户输入 `/help`
- **THEN** 客户端显示命令结果，消息来源标记为命令响应

#### Scenario: 无权限命令

- **WHEN** 用户缺少命令权限
- **THEN** 返回权限错误，不执行副作用

### Requirement: 应用令牌

Bot 与 Webhook MUST 使用独立令牌，可撤销、可限流，并支持最小权限范围。

#### Scenario: 撤销令牌

- **WHEN** 管理员撤销 Bot 令牌
- **THEN** 该 Bot 后续请求返回 401

#### Scenario: 令牌限流

- **WHEN** Bot 超过调用频率
- **THEN** 返回 429 并带重试时间

### Requirement: Bot/Webhook 消息标识与快捷回应

客户端 SHALL 区分机器人 / Webhook 消息与普通用户消息，并允许用户不打开表情选择器就回应这类消息。

#### Scenario: 显示 BOT 徽标

- **WHEN** 消息的 `author.bot` 为 true
- **THEN** 作者名旁显示「BOT」徽标；普通用户消息不显示

#### Scenario: 显示 Webhook 名称

- **WHEN** 消息 `payload.webhook_name` 非空
- **THEN** 作者行显示「via 名称」，便于确认推送来源

#### Scenario: 一键回应

- **WHEN** 用户点击 Bot 消息下方的 👍 / 🎉 / 👀
- **THEN** 立即新增该回应并上报服务端；再次点击同一表情则取消

#### Scenario: 失败提示

- **WHEN** 快捷回应请求失败
- **THEN** 客户端显示错误提示，其他消息与已有回应不受影响

### Requirement: Webhook 投递统计

服务器 Webhook 列表 SHALL 返回每个 Webhook 的累计投递数与最近投递时间，供管理页判断其是否正常工作；已删除的消息 MUST NOT 计入。

#### Scenario: 有投递记录

- **WHEN** Webhook 已成功投递 2 条消息后查看列表
- **THEN** 该 Webhook 返回 `delivery_count=2` 与最近一条消息的 `last_delivery_at`

#### Scenario: 从未投递

- **WHEN** Webhook 创建后还没有投递
- **THEN** `delivery_count=0`、`last_delivery_at=null`，客户端显示「尚未投递」

#### Scenario: 已删除消息

- **WHEN** 投递出的消息被删除
- **THEN** 统计数量相应减少，最近时间取剩余消息中最新的

### Requirement: Webhook 最近投递预览

Webhook 列表 SHALL 返回最近一次投递消息的内容摘要，供管理页确认推送内容；摘要 MUST 去换行并限制长度。

#### Scenario: 显示最近内容

- **WHEN** Webhook 最近投递了「构建成功：main@abc」
- **THEN** 列表返回 `last_delivery_preview="构建成功：main@abc"`，管理页显示「最近：…」

#### Scenario: 长内容截断

- **WHEN** 最近消息正文超过 80 字或包含换行
- **THEN** 返回去换行后的前 80 字，界面单行省略

#### Scenario: 最新消息被删除

- **WHEN** 最近一条投递消息被删除
- **THEN** 预览退回到剩余消息中最新的一条；没有剩余时为空

### Requirement: Webhook 最近投递历史

Webhook 列表 SHALL 返回每个 Webhook 最近最多 5 条投递消息的摘要与时间，供管理页快速确认连续推送是否到达。

#### Scenario: 展示最近五条

- **WHEN** Webhook 已投递 6 条消息
- **THEN** `recent_deliveries` 返回最新 5 条，按时间从新到旧

#### Scenario: 不足五条

- **WHEN** Webhook 只投递过 2 条
- **THEN** 返回这 2 条，管理页显示两行

#### Scenario: 已删除消息

- **WHEN** 某条历史投递被删除
- **THEN** 该条不出现，列表自动由更早的一条补齐（仍最多 5 条）

#### Scenario: 摘要格式

- **WHEN** 投递内容含换行或超过 80 字
- **THEN** 列表内容去换行并截断为 80 字，界面单行省略

### Requirement: Bot 最近活动

Bot 列表 SHALL 返回每个 Bot 在当前服务器内发出的消息数、最近活动时间与最近内容摘要，供管理页判断其是否在工作。

#### Scenario: 有活动

- **WHEN** Bot 已在本服务器发过 2 条消息后查看列表
- **THEN** 返回 `message_count=2`、最近时间与最近一条消息摘要

#### Scenario: 从未发言

- **WHEN** Bot 创建后未发送消息
- **THEN** `message_count=0`、时间为空，管理页显示「尚未发消息」

#### Scenario: 只统计本服务器

- **WHEN** 同一 Bot 账号也在其它服务器发言
- **THEN** 当前服务器的统计不包含其它服务器的消息

#### Scenario: 已删除消息

- **WHEN** Bot 的某条消息被删除
- **THEN** 统计数量减少，摘要回退到剩余最新一条

### Requirement: Webhook 测试投递

管理员 SHALL 能在服务器设置里让指定 Webhook 向绑定频道发送一条测试消息，用于验证配置，且无需暴露 Webhook token。

#### Scenario: 发送测试消息

- **WHEN** 管理员点击某 Webhook 的「测试」
- **THEN** 该频道收到一条由 Webhook Bot 发出的「Webhook 测试消息」，消息带 BOT 徽标与 via 来源

#### Scenario: 统计更新

- **WHEN** 测试消息发送成功
- **THEN** 该 Webhook 的投递数 +1，最近投递时间与最近 5 条历史同步更新

#### Scenario: 权限与撤销

- **WHEN** 非 MANAGE_SERVER 用户调用，或 Webhook 已撤销
- **THEN** 分别返回 403 / 404，不产生消息

#### Scenario: 限流

- **WHEN** 短时间内连续点击测试
- **THEN** 超过 Webhook 限流后返回 429，客户端提示失败原因

### Requirement: 斜杠命令调用统计

系统 SHALL 记录每个自定义斜杠命令的累计调用次数与最近调用时间，并在管理列表中返回；失败或未找到命令 MUST NOT 计数。

#### Scenario: 调用后统计

- **WHEN** 成员成功执行 `/deploy prod`
- **THEN** 该命令 `use_count` +1，`last_used_at` 更新为本次时间

#### Scenario: 管理页展示

- **WHEN** 管理员打开服务器设置 → 斜杠命令
- **THEN** 自定义命令显示「已调用 N 次」与「最近 HH:MM」

#### Scenario: 内置命令

- **WHEN** 命令是纯内置 `/help` 或 `/shrug`
- **THEN** 列表显示「内置命令」，不伪造调用次数

#### Scenario: 未找到或失败

- **WHEN** 请求不存在的命令，或发送失败
- **THEN** 不增加任何统计

#### Scenario: 旧数据库迁移

- **WHEN** 对已有数据库执行 `alembic upgrade head`
- **THEN** 增加两列，旧命令 `use_count=0`、`last_used_at=NULL`

### Requirement: 斜杠命令按用户与频道细分

系统 SHALL 记录每次成功调用斜杠命令的用户与频道，并在命令列表中返回调用最多的用户/频道摘要。

#### Scenario: 用户细分

- **WHEN** 阿岚调用 `/deploy` 2 次、小明 1 次
- **THEN** 管理页显示「用户：阿岚 2 · 小明 1」

#### Scenario: 频道细分

- **WHEN** `/deploy` 在 #一般 调用 2 次、#dev 1 次
- **THEN** 管理页显示「频道：#一般 2 · #dev 1」

#### Scenario: 内置命令

- **WHEN** 用户执行 `/help` 或 `/shrug`
- **THEN** 明细同样记录并显示，尽管没有自定义命令行

#### Scenario: 前 3 名

- **WHEN** 某命令有超过 3 个用户或频道
- **THEN** 只返回调用次数/最近时间最高的 3 个

#### Scenario: 老数据

- **WHEN** 命令在明细表上线前已有调用
- **THEN** 总次数仍显示，用户/频道明细为空，不报错

#### Scenario: 失败调用

- **WHEN** 命令不存在或执行失败
- **THEN** 不写入明细，也不增加总次数

### Requirement: 命令用量按时间段筛选

系统 SHALL 支持按最近天数筛选斜杠命令用量，并让总次数、最近时间与用户/频道细分都遵循同一时间范围。

#### Scenario: 近 7 天

- **WHEN** 管理员选择「近 7 天」
- **THEN** 只统计最近 7 天的调用明细，范围外的历史计数不计入

#### Scenario: 全部

- **WHEN** 管理员选择「全部」
- **THEN** 显示累计次数与全部时间的用户/频道前 3

#### Scenario: 老数据

- **WHEN** 命令只有明细表上线前的历史总数
- **THEN** 「全部」仍显示历史总数；选择时间范围后显示 0 或范围内的明细

#### Scenario: 切换范围

- **WHEN** 用户从「近 7 天」切到「近 30 天」
- **THEN** 客户端清空缓存并重新请求，界面不会残留上一个范围的数字

#### Scenario: 非法范围

- **WHEN** 请求 `range_days` 大于 3650 或小于 0
- **THEN** 返回 422，不执行查询

### Requirement: 命令用量趋势

系统 SHALL 按天返回斜杠命令的调用趋势，并在管理页以迷你柱状图展示；趋势范围 MUST 与统计范围一致。

#### Scenario: 全部范围

- **WHEN** 统计范围是「全部」
- **THEN** 趋势包含最近 14 天（含今天），每天一个点，零填充

#### Scenario: 近 7 天 / 近 30 天

- **WHEN** 用户选择「近 7 天」或「近 30 天」
- **THEN** 趋势点数分别为 7 / 30，且只统计对应时间段内的调用

#### Scenario: 有调用

- **WHEN** 最近一天有 3 次调用、其余为 0
- **THEN** 最后一根柱子最高，并显示「峰值 3」

#### Scenario: 无调用

- **WHEN** 范围内没有任何调用
- **THEN** 显示平坦的占位柱与「暂无调用」，不绘制误导性峰值

#### Scenario: 日期格式

- **WHEN** 客户端解析趋势点
- **THEN** `date` 为 `YYYY-MM-DD`，最后一点是今天

### Requirement: Bot 应用目录

开发者 SHALL 能创建、发布与下架 Bot 应用；服务器管理员 MUST 能安装公开应用到本服务器；开发者 MUST 能查看安装并轮换令牌。

#### Scenario: 创建应用

- **WHEN** 开发者创建应用
- **THEN** 返回 client_id 与一次性 client_secret，应用默认未发布

#### Scenario: 发布应用

- **WHEN** 所有者将应用设为 published
- **THEN** 应用出现在公开目录

#### Scenario: 安装应用

- **WHEN** 管理员安装已发布应用到服务器
- **THEN** Bot 加入服务器并创建安装令牌，重复安装幂等

#### Scenario: 权限

- **WHEN** 非管理员安装，或安装未发布且非自己的应用
- **THEN** 返回 403/404

#### Scenario: 查看安装

- **WHEN** 所有者请求应用安装列表
- **THEN** 返回服务器名与安装时间，其他人不可见

#### Scenario: 轮换令牌

- **WHEN** 所有者按服务器轮换令牌
- **THEN** 旧令牌撤销，新令牌只在本次响应返回

#### Scenario: 客户端目录

- **WHEN** 管理员打开集成页
- **THEN** 显示公开应用并可一键安装，已安装显示状态

### Requirement: 服务器事件订阅

管理员 SHALL 能配置服务器事件订阅；服务端 MUST 按事件游标顺序签名投递。

#### Scenario: 创建订阅

- **WHEN** 管理员提交合法 URL 与至少 16 位密钥
- **THEN** 订阅启用并出现在列表

#### Scenario: 投递事件

- **WHEN** 服务器产生新的 GatewayEvent
- **THEN** 后台把事件 POST 到 URL，并带 `X-DGPUI-Signature`

#### Scenario: 事件过滤

- **WHEN** 订阅只包含 `MESSAGE_CREATE`
- **THEN** 其他事件只推进游标不投递

#### Scenario: 失败

- **WHEN** 外部 URL 返回 500 或超时
- **THEN** 记录状态与错误，游标继续推进

#### Scenario: 删除

- **WHEN** 管理员删除订阅
- **THEN** 后续事件不再投递

#### Scenario: 数量限制

- **WHEN** 已有 10 个订阅仍创建
- **THEN** 返回 400

### Requirement: 应用目录上架审核

开发者 SHALL 先提交应用审核；平台管理员 MUST 审核通过后应用才进入公开目录。

#### Scenario: 送审

- **WHEN** 开发者提交名称、描述、分类合法的应用
- **THEN** 应用状态变为 `pending`，`published=false`，出现在审核队列

#### Scenario: 审核通过

- **WHEN** 平台管理员通过待审应用
- **THEN** 应用状态变为 `approved`，`published=true`，进入应用目录

#### Scenario: 审核拒绝

- **WHEN** 平台管理员拒绝且填写审核意见
- **THEN** 应用状态变为 `rejected`，开发者收到通知，可修改后重新送审

#### Scenario: 拒绝缺少意见

- **WHEN** 管理员拒绝时未填写审核意见
- **THEN** 返回 400

#### Scenario: 非管理员

- **WHEN** 普通用户访问审核队列或审核接口
- **THEN** 返回 403

#### Scenario: 兼容旧上架

- **WHEN** 开发者对应用执行 `PATCH published=true`
- **THEN** 不直接上架，而是转为送审

### Requirement: 应用权限清单与安装授权

应用 SHALL 声明 scope 与权限；服务器安装应用 MUST 只授予应用声明过的权限子集。

#### Scenario: 声明权限

- **WHEN** 开发者创建应用并选择发送消息与嵌入链接
- **THEN** 应用详情返回对应权限清单

#### Scenario: 非法权限

- **WHEN** 创建或更新应用时提交未知权限
- **THEN** 返回 400

#### Scenario: 安装子集

- **WHEN** 管理员安装应用并只授予部分权限
- **THEN** 安装令牌记录该子集，响应返回实际授予权限

#### Scenario: 越权安装

- **WHEN** 管理员请求应用未声明的权限
- **THEN** 返回 400 且安装不变

#### Scenario: 默认安装

- **WHEN** 旧客户端安装应用且不传权限
- **THEN** 授予应用声明的全部权限

### Requirement: 应用目录搜索与筛选

应用目录 SHALL 支持按关键词、分类与排序筛选。

#### Scenario: 关键词搜索

- **WHEN** 请求 `GET /apps?q=搜索测试`
- **THEN** 只返回名称或描述包含该关键词的应用

#### Scenario: 分类筛选

- **WHEN** 请求 `GET /apps?category=game`
- **THEN** 只返回游戏分类应用

#### Scenario: 热门排序

- **WHEN** 请求 `GET /apps?sort=popular`
- **THEN** 按安装数从高到低返回

#### Scenario: 无结果

- **WHEN** 没有应用匹配关键词
- **THEN** 返回空数组

### Requirement: 安装权限运行时校验

Bot 令牌 SHALL 受安装授权约束，实际权限 MUST 为安装权限与服务器角色权限的交集。

#### Scenario: 有发送权限

- **WHEN** 应用安装时授予 `SEND_MESSAGES`，令牌向该服务器频道发消息
- **THEN** 消息正常创建

#### Scenario: 缺少发送权限

- **WHEN** 应用只授予 `VIEW_CHANNEL`，令牌尝试发消息
- **THEN** 返回 403 且消息不落库

#### Scenario: 缺少附件权限

- **WHEN** 令牌只有 `SEND_MESSAGES`，请求携带附件
- **THEN** 返回 403 并提示缺少 `ATTACH_FILES`

#### Scenario: 跨服务器使用

- **WHEN** 令牌向未安装该应用的服务器发消息
- **THEN** 返回 404

#### Scenario: 轮换令牌

- **WHEN** 开发者轮换安装令牌
- **THEN** 新令牌继承原安装权限

#### Scenario: 旧令牌兼容

- **WHEN** 安装令牌权限为 `NULL`
- **THEN** 不做安装级限制，沿用服务器角色权限

### Requirement: Bot WebSocket Gateway

Bot SHALL 能使用安装令牌连接 WebSocket，并只接收安装服务器内、权限允许的事件。

#### Scenario: 鉴权成功

- **WHEN** Bot 使用有效安装令牌连接 `/ws/bot`
- **THEN** 连接建立并收到 `READY`，包含服务器、权限、intents 与心跳间隔

#### Scenario: 无效令牌

- **WHEN** 使用无效或已撤销令牌连接
- **THEN** 服务端以 4001 关闭，不建立连接

#### Scenario: 权限过滤

- **WHEN** 应用未声明 `READ_MESSAGE_HISTORY`
- **THEN** 不推送 `MESSAGE_CREATE`

#### Scenario: intents 过滤

- **WHEN** 连接指定 `intents=MESSAGE_CREATE`
- **THEN** 只推送 `MESSAGE_CREATE` 类事件

#### Scenario: 跨服务器隔离

- **WHEN** 令牌安装在某服务器
- **THEN** 不会收到其他服务器事件

#### Scenario: 游标补发

- **WHEN** 使用未过期 `since` 重连
- **THEN** 补发游标之后已落库且允许的事件

#### Scenario: 心跳

- **WHEN** Bot 发送 `PING`
- **THEN** 服务端返回 `PONG`

#### Scenario: 令牌撤销

- **WHEN** 管理员撤销或轮换安装令牌
- **THEN** 对应 Bot 连接被摘除

#### Scenario: 旧令牌

- **WHEN** 安装令牌权限为 `NULL`
- **THEN** 按 Bot 用户服务器角色权限过滤事件

### Requirement: 应用安装与使用分析

应用所有者 SHALL 能查看安装与消息使用分析。

#### Scenario: 安装统计

- **WHEN** 应用安装在 2 个服务器且令牌有效
- **THEN** 返回总安装 2、活跃安装 2

#### Scenario: 轮换不重复计数

- **WHEN** 同一服务器轮换过令牌
- **THEN** 安装数仍按服务器计为 1

#### Scenario: 消息统计

- **WHEN** Bot 在安装服务器内发送消息
- **THEN** 消息总数与每日序列包含这些消息

#### Scenario: 时间窗口

- **WHEN** 请求 `days=30`
- **THEN** 返回 30 天每日序列，消息只统计窗口内

#### Scenario: 非所有者

- **WHEN** 非应用所有者请求分析
- **THEN** 返回 404

#### Scenario: 非法天数

- **WHEN** `days` 小于 1 或大于 90
- **THEN** 返回 422

### Requirement: 应用评分与评价

安装了应用的用户 SHALL 能提交 1–5 星评分与可选评价。

#### Scenario: 提交评分

- **WHEN** 已安装应用所在服务器的成员提交 5 星
- **THEN** 评分保存，返回平均分与评价数

#### Scenario: 更新评分

- **WHEN** 同一用户再次提交不同星级
- **THEN** 更新原评分，评价数不变

#### Scenario: 删除评分

- **WHEN** 用户删除自己的评分
- **THEN** 该评分从汇总中移除

#### Scenario: 非安装成员

- **WHEN** 未安装该应用服务器的用户提交评分
- **THEN** 返回 403

#### Scenario: 非法星级

- **WHEN** 提交 0 或 6 星
- **THEN** 返回 422

#### Scenario: 目录平均分

- **WHEN** 请求应用目录
- **THEN** 每个应用返回 `rating_average` 与 `rating_count`

#### Scenario: 评价列表

- **WHEN** 请求应用评价
- **THEN** 返回平均分、1–5 星分布、我的评分与最近评价

### Requirement: 开发者应用搜索

客户端 SHALL 在开发者页「我的应用」与应用审核页「待审队列」提供关键词搜索。

#### Scenario: 搜索我的应用

- **WHEN** 开发者在我的应用搜索框输入关键字
- **THEN** 只显示名称或描述包含该关键字（不区分大小写、忽略首尾空白）的应用，送审、下架与分析操作仍作用于对应应用

#### Scenario: 搜索待审应用

- **WHEN** 平台管理员在待审队列搜索框输入关键字
- **THEN** 只显示名称、描述或开发者名称包含该关键字的待审应用，通过或拒绝仍作用于对应应用

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的应用
- **THEN** 我的应用显示「没有匹配的应用」，待审队列显示「没有匹配的待审应用」

### Requirement: 待审服务器搜索

客户端 SHALL 在平台管理员服务器审核页的待审队列提供关键词搜索。

#### Scenario: 过滤待审服务器

- **WHEN** 管理员在待审队列搜索框输入关键字
- **THEN** 只显示名称、描述或所有者名称包含该关键字（不区分大小写、忽略首尾空白）的待审服务器，通过或拒绝仍作用于对应服务器

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的待审服务器
- **THEN** 显示「没有匹配的待审服务器。」；清空关键字后恢复显示全部待审服务器

### Requirement: 机器人 / Webhook 列表搜索

客户端 SHALL 在服务器机器人 / Webhook 设置页为机器人与 Webhook 列表提供名称搜索。

#### Scenario: 搜索机器人

- **WHEN** 管理员在机器人搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的机器人，撤销仍作用于对应机器人

#### Scenario: 搜索 Webhook

- **WHEN** 管理员在 Webhook 搜索框输入关键字
- **THEN** 只显示名称包含该关键字的 Webhook，撤销仍作用于对应 Webhook

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配项
- **THEN** 机器人列表显示「没有匹配的机器人。」，Webhook 列表显示「没有匹配的 Webhook。」

### Requirement: 事件订阅搜索

客户端 SHALL 在服务器事件订阅列表提供关键词搜索。

#### Scenario: 过滤事件订阅

- **WHEN** 管理员在事件订阅搜索框输入关键字
- **THEN** 只显示 URL 或订阅事件名包含该关键字（不区分大小写、忽略首尾空白）的订阅，删除仍作用于对应订阅

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的事件订阅
- **THEN** 显示「没有匹配的事件订阅。」；清空关键字后恢复显示全部事件订阅
