# social-graph Specification

## Purpose

定义用户之间的社交关系：好友请求、双向好友、好友分组与屏蔽。它决定好友页、私信入口和成员菜单能看到谁、能否发起会话。

## Requirements

### Requirement: 好友请求的发送与去重

系统 SHALL 允许已登录用户向另一个用户发送好友请求，请求以 `from_user + to_user + state=pending` 唯一。系统 MUST 拒绝向自己发送、拒绝目标不存在或已被屏蔽的请求，并对重复的 pending 请求返回 409。

#### Scenario: 发送好友请求

- **WHEN** 用户 A 向用户 B 的 `用户名#标签` 发送请求且双方无 pending 请求、无屏蔽关系
- **THEN** 系统创建 `pending` 请求，返回请求 id 与创建时间，并向 B 推送 `FRIEND_REQUEST_CREATE`

#### Scenario: 重复请求

- **WHEN** A 在 B 尚未处理时再次发送好友请求
- **THEN** 系统返回 409 `CONFLICT`，且不产生第二条 pending 记录

#### Scenario: 被屏蔽时发送

- **WHEN** B 已屏蔽 A，或 A 已屏蔽 B，A 仍尝试发送好友请求
- **THEN** 系统返回 404 `NOT_FOUND`，不泄露屏蔽关系

#### Scenario: 向自己发送

- **WHEN** A 使用自己的 `用户名#标签` 发送好友请求
- **THEN** 系统返回 400 `VALIDATION_ERROR`，`field=username`

### Requirement: 好友请求的处理

系统 SHALL 仅允许请求接收者接受或拒绝 pending 请求。接受后 MUST 在同一个事务内建立双向好友关系并把请求置为 `accepted`；拒绝后请求置为 `rejected`，不得再次处理。

#### Scenario: 接受请求

- **WHEN** B 接受 A 发来的 pending 请求
- **THEN** 系统写入 A→B、B→A 两条好友记录，请求变为 `accepted`，双方收到好友列表更新

#### Scenario: 非接收者处理

- **WHEN** 用户 C 尝试接受发给 B 的请求
- **THEN** 系统返回 404 `NOT_FOUND`

#### Scenario: 处理已结束的请求

- **WHEN** B 对已 `accepted` 或 `rejected` 的请求再次调用接受/拒绝
- **THEN** 系统返回 409 `CONFLICT`，好友关系不被重复创建

### Requirement: 双向好友与删除

好友关系 SHALL 以两行记录表示（A→B、B→A），删除好友 MUST 同时删除两行，并从所有好友分组中移除。好友列表 MUST 返回在线状态与所属分组。

#### Scenario: 删除好友

- **WHEN** A 删除好友 B
- **THEN** 两行好友记录被删除，B 的好友列表中不再出现 A，双方收到 `FRIEND_REQUEST_DELETE` 类的刷新信号

#### Scenario: 好友列表字段

- **WHEN** A 请求 `GET /friends`
- **THEN** 每一项包含用户 id、显示名、头像色、`status`（online/idle/dnd/offline）、`group_id`，且不包含已被屏蔽的用户

### Requirement: 好友分组的顺序与归属

系统 SHALL 允许用户创建、重命名、删除好友分组并整体重排顺序。删除分组 MUST 把组内好友改为未分组，而不是删除好友。分组名在同一用户下 MUST 唯一。

#### Scenario: 重命名重名分组

- **WHEN** A 把分组重命名为自己已有分组的同名
- **THEN** 系统返回 409 `CONFLICT`

#### Scenario: 整表重排

- **WHEN** A 提交包含全部 group_id 的新顺序
- **THEN** 系统按提交顺序写回 `position`，缺项或重复 id 返回 400

#### Scenario: 删除分组

- **WHEN** A 删除仍有成员的分组
- **THEN** 组内好友的 `group_id` 置空，好友关系保留

### Requirement: 屏蔽的可见性效果

系统 SHALL 支持屏蔽与取消屏蔽用户，操作 MUST 幂等。被屏蔽双方 MUST 无法互相发送好友请求、私信或看到对方在线状态；成员列表与历史消息不被删除。

#### Scenario: 屏蔽后不可私信

- **WHEN** A 屏蔽 B 后尝试创建或复用与 B 的 DM
- **THEN** 系统返回 403 `MISSING_PERMISSION`，不创建会话

#### Scenario: 重复屏蔽

- **WHEN** A 对同一用户重复调用屏蔽或取消屏蔽
- **THEN** 系统返回当前屏蔽状态，不报错且不产生重复记录

#### Scenario: 屏蔽列表

- **WHEN** A 请求 `GET /blocks`
- **THEN** 返回被屏蔽用户的基本资料与屏蔽时间，不返回对方是否也屏蔽了 A

### Requirement: 活动提醒投递

服务端 SHALL 在活动开始前为已报名成员投递提醒通知。

#### Scenario: 到期投递

- **WHEN** 当前时间达到 `starts_at - reminder_minutes`
- **THEN** 为报名成员创建一条活动提醒通知

#### Scenario: 幂等

- **WHEN** 同一报名已投递
- **THEN** 后续扫描不再重复通知

#### Scenario: 时间变更

- **WHEN** 活动开始时间被修改
- **THEN** 清空该活动的已投递标记，按新时间重新提醒

#### Scenario: 活动已结束

- **WHEN** 扫描到已结束的活动
- **THEN** 只标记不再投递，不产生通知

#### Scenario: 通知跳转

- **WHEN** 活动绑定频道
- **THEN** 通知目标为该频道；未绑定则使用服务器第一个频道

### Requirement: 活动开始通知

服务端 SHALL 在活动开始时为已报名成员投递一次开始通知。

#### Scenario: 开始投递

- **WHEN** 活动开始且仍未结束
- **THEN** 为每位已报名成员创建一条「活动已开始」通知

#### Scenario: 幂等

- **WHEN** 同一报名已收到开始通知
- **THEN** 后续扫描不再重复投递

#### Scenario: 不提醒报名

- **WHEN** 成员选择了开始前不提醒
- **THEN** 活动开始时仍会收到开始通知

#### Scenario: 时间变更

- **WHEN** 活动开始时间被修改
- **THEN** 清空开始通知标记，按新时间重新投递

#### Scenario: 已结束

- **WHEN** 扫描到早已结束的活动
- **THEN** 只标记不再通知

#### Scenario: 跳转

- **WHEN** 活动绑定频道
- **THEN** 通知目标为该频道；未绑定则使用服务器第一个频道

### Requirement: 活动签到

已报名成员 SHALL 能对活动签到并统计出席人数。

#### Scenario: 签到

- **WHEN** 已报名成员请求签到
- **THEN** 记录签到时间并返回签到状态与人数

#### Scenario: 重复签到

- **WHEN** 已签到成员再次签到
- **THEN** 保持已签到且人数不重复增加

#### Scenario: 取消签到

- **WHEN** 成员取消签到
- **THEN** 清除签到时间并减少签到人数

#### Scenario: 未报名

- **WHEN** 未报名成员请求签到
- **THEN** 返回 400

#### Scenario: 取消报名

- **WHEN** 已签到成员取消报名
- **THEN** 签到记录随报名行删除

### Requirement: 活动出席明细

活动报名列表 SHALL 返回签到状态。

#### Scenario: 已签到

- **WHEN** 管理员或成员拉取活动报名列表
- **THEN** 每位报名成员包含 `checked_in` 与 `checked_in_at`

#### Scenario: 未签到

- **WHEN** 报名成员尚未签到
- **THEN** `checked_in` 为 false，签到时间为 null

#### Scenario: 取消报名

- **WHEN** 成员取消报名
- **THEN** 该成员不再出现在报名列表

### Requirement: 活动结束回顾

服务端 SHALL 在活动结束后为报名成员投递一次回顾通知。

#### Scenario: 已结束

- **WHEN** 活动时长结束且仍有报名记录
- **THEN** 为每位报名成员创建一条回顾通知

#### Scenario: 回顾内容

- **WHEN** 投递回顾
- **THEN** 正文包含报名人数与签到人数

#### Scenario: 幂等

- **WHEN** 同一报名已收到回顾
- **THEN** 后续扫描不再重复投递

#### Scenario: 未结束

- **WHEN** 活动仍在进行
- **THEN** 不投递回顾

#### Scenario: 时间变更

- **WHEN** 活动开始时间被修改
- **THEN** 清空回顾标记，按新结束时间重新投递

### Requirement: 活动日历订阅

服务器 SHALL 能生成只读活动 iCal 订阅链接。

#### Scenario: 生成链接

- **WHEN** 管理员请求生成活动订阅
- **THEN** 返回一次性明文 token 对应的 `.ics` 链接

#### Scenario: 公开订阅

- **WHEN** 日历客户端请求有效订阅链接
- **THEN** 返回未来 180 天活动的 VCALENDAR

#### Scenario: 事件内容

- **WHEN** 生成 VEVENT
- **THEN** 包含标题、描述、频道地点与开始/结束时间

#### Scenario: 转义

- **WHEN** 标题或描述包含逗号、分号、反斜杠或换行
- **THEN** 按 iCal 规则转义

#### Scenario: 撤销

- **WHEN** 管理员撤销订阅
- **THEN** 旧链接返回 404

#### Scenario: 权限

- **WHEN** 非管理员请求生成或撤销
- **THEN** 返回 403

### Requirement: 活动订阅状态

服务器 SHALL 提供活动订阅状态查询。

#### Scenario: 未开启

- **WHEN** 管理员查询且未生成订阅
- **THEN** 返回 `enabled=false` 与空时间

#### Scenario: 已开启

- **WHEN** 管理员已生成订阅
- **THEN** 返回 `enabled=true` 与生成时间

#### Scenario: 撤销

- **WHEN** 管理员撤销订阅
- **THEN** 状态恢复为未开启

#### Scenario: 权限

- **WHEN** 非管理员查询状态
- **THEN** 返回 403

### Requirement: 新成员加入通知

服务器 SHALL 在开启通知时向所有者提示新成员加入。

#### Scenario: 邀请加入

- **WHEN** 成员通过邀请加入且开关开启
- **THEN** 所有者收到一条含成员名与加入来源的通知

#### Scenario: 发现页加入

- **WHEN** 成员通过发现页加入且开关开启
- **THEN** 所有者收到同类通知

#### Scenario: 关闭

- **WHEN** 所有者关闭新成员通知
- **THEN** 后续加入不再产生通知

#### Scenario: 加入者本人

- **WHEN** 所有者本人加入自己的服务器
- **THEN** 不产生通知

#### Scenario: 无频道

- **WHEN** 服务器没有任何频道
- **THEN** 跳过通知，不报错

### Requirement: 入群欢迎消息

服务器 SHALL 在配置频道为新成员发送系统欢迎消息。

#### Scenario: 邀请加入

- **WHEN** 成员通过邀请加入且配置了欢迎频道
- **THEN** 频道新增一条含成员名与服务器名的系统消息

#### Scenario: 发现页加入

- **WHEN** 成员通过发现页加入
- **THEN** 同样发送欢迎消息

#### Scenario: 关闭

- **WHEN** 欢迎频道为 None
- **THEN** 不发送欢迎消息

#### Scenario: 非法频道

- **WHEN** 配置的频道不属于服务器或不是文字频道
- **THEN** PATCH 返回 404

#### Scenario: 实时

- **WHEN** 欢迎消息写入
- **THEN** 通过 MESSAGE_CREATE 推送到服务器

#### Scenario: 机器人作者

- **WHEN** 客户端渲染欢迎消息
- **THEN** 作者显示为系统机器人

### Requirement: 欢迎语模板

服务器 SHALL 支持自定义入群欢迎语。

#### Scenario: 模板替换

- **WHEN** 配置了含 `{user}` 与 `{server}` 的模板
- **THEN** 欢迎消息替换为成员名与服务器名

#### Scenario: 默认文案

- **WHEN** 模板为空
- **THEN** 使用默认欢迎语

#### Scenario: 长度上限

- **WHEN** 模板超过 200 字
- **THEN** PATCH 拒绝请求

#### Scenario: 关闭欢迎

- **WHEN** 欢迎频道为 None
- **THEN** 不发送消息，模板保留

### Requirement: 成员增长统计

服务器 SHALL 记录成员加入/离开并提供管理员统计。

#### Scenario: 加入事件

- **WHEN** 成员通过创建、邀请或发现页加入
- **THEN** 写入含来源的 join 事件

#### Scenario: 离开事件

- **WHEN** 成员主动离开服务器
- **THEN** 写入 leave 事件

#### Scenario: 统计接口

- **WHEN** 管理员请求近 N 天成员增长
- **THEN** 返回加入、离开、净增、每日趋势与来源排行

#### Scenario: 权限

- **WHEN** 非管理员请求
- **THEN** 返回 403

#### Scenario: 空数据

- **WHEN** 期间没有事件
- **THEN** 返回 0 与空列表

### Requirement: 成员增长来源钻取

管理员 SHALL 能按加入来源筛选成员增长统计。

#### Scenario: 按来源筛选

- **WHEN** 请求带有 `source`
- **THEN** 只统计该来源的加入事件

#### Scenario: 每日趋势

- **WHEN** 指定来源
- **THEN** 每日趋势只含该来源的加入

#### Scenario: 离开

- **WHEN** 指定来源
- **THEN** 离开数为 0

#### Scenario: 来源列表

- **WHEN** 指定来源
- **THEN** 来源列表只含该来源及数量

#### Scenario: 空匹配

- **WHEN** 来源没有匹配事件
- **THEN** 返回 0 与空列表

### Requirement: 活动通知类型

活动提醒、开始与回顾通知 SHALL 使用独立通知类型。

#### Scenario: 提醒

- **WHEN** 活动开始前提醒投递
- **THEN** 通知 kind 为 `event`

#### Scenario: 开始

- **WHEN** 活动开始通知投递
- **THEN** 通知 kind 为 `event`

#### Scenario: 回顾

- **WHEN** 活动回顾投递
- **THEN** 通知 kind 为 `event`

#### Scenario: 兼容

- **WHEN** 客户端收到旧 `reminder` 通知
- **THEN** 仍按消息提醒展示

### Requirement: 成员加入元数据

成员列表 SHALL 返回加入顺序与加入时长。

#### Scenario: 加入顺序

- **WHEN** 请求成员列表
- **THEN** 每位成员包含按 joined_at 升序计算的 `joined_rank`

#### Scenario: 加入分钟

- **WHEN** 请求成员列表
- **THEN** 每位成员包含加入至今的分钟数

#### Scenario: 新加入

- **WHEN** 成员刚加入
- **THEN** `joined_minutes` 为 0 且 `joined_rank` 最大

#### Scenario: 负值

- **WHEN** 服务器时间与成员时间存在偏差
- **THEN** 分钟数不小于 0

### Requirement: 入群自动角色

服务器 SHALL 在成员加入时自动分配配置的角色。

#### Scenario: 邀请加入

- **WHEN** 成员通过邀请加入且配置了自动角色
- **THEN** 成员获得这些角色

#### Scenario: 发现页加入

- **WHEN** 成员通过发现页加入
- **THEN** 同样获得自动角色

#### Scenario: 非法角色

- **WHEN** PATCH 包含其它服务器或 @everyone 角色
- **THEN** 返回 404

#### Scenario: 去重与上限

- **WHEN** 提交重复角色或超过 10 个
- **THEN** 去重并限制为 10 个

#### Scenario: 空配置

- **WHEN** 未配置自动角色
- **THEN** 仅保留 @everyone

### Requirement: 自我分配角色

服务器 SHALL 允许成员领取管理员开放的角色。

#### Scenario: 可领取列表

- **WHEN** 成员请求自我角色
- **THEN** 返回开放角色及当前领取状态

#### Scenario: 领取

- **WHEN** 成员领取开放角色
- **THEN** 写入成员角色并幂等

#### Scenario: 取消

- **WHEN** 成员取消领取
- **THEN** 删除成员角色

#### Scenario: 非开放角色

- **WHEN** 成员尝试领取未开放角色
- **THEN** 返回 404

#### Scenario: 配置上限

- **WHEN** 管理员配置超过 10 个或非法角色
- **THEN** 去重并拒绝非法角色

### Requirement: 自我角色审计

自我角色变更 SHALL 写入服务器审计日志。

#### Scenario: 领取

- **WHEN** 成员领取自我角色
- **THEN** 审计日志新增含角色名的领取记录

#### Scenario: 取消

- **WHEN** 成员取消自我角色
- **THEN** 审计日志新增含角色名的取消记录

#### Scenario: 幂等

- **WHEN** 重复领取已领取角色
- **THEN** 不产生重复审计

### Requirement: 审计相对时间

审计接口 SHALL 返回条目相对当前时间的分钟数。

#### Scenario: 新日志

- **WHEN** 审计条目刚创建
- **THEN** `minutes_ago` 为 0

#### Scenario: 旧日志

- **WHEN** 条目创建较早
- **THEN** 返回对应分钟数

#### Scenario: 时钟偏差

- **WHEN** 创建时间晚于当前时间
- **THEN** 分钟数归 0

### Requirement: 审计分页游标

审计接口 SHALL 支持按 `before` 游标加载更早日志。

#### Scenario: 游标

- **WHEN** 请求带最旧条目 ID
- **THEN** 返回该条之前的日志

#### Scenario: 末页

- **WHEN** 没有更早日志
- **THEN** `items` 为空且 `has_more=false`

#### Scenario: 越界

- **WHEN** 游标不存在
- **THEN** 返回空列表，不报错

### Requirement: 审计按时间清理

服务器 SHALL 支持只清理指定天数之前的审计日志。

#### Scenario: 按天数清理

- **WHEN** 管理员请求清理 30 天前
- **THEN** 删除更早日志并返回数量

#### Scenario: 新增日志

- **WHEN** 清理完成
- **THEN** 写入一条含天数与数量的审计

#### Scenario: 全量清空

- **WHEN** 未指定天数
- **THEN** 保持原有全部清空行为

#### Scenario: 权限

- **WHEN** 非所有者请求
- **THEN** 返回 403

#### Scenario: 参数边界

- **WHEN** 天数小于 1 或大于 365
- **THEN** 返回参数错误

### Requirement: 服务器图标上传

服务器 SHALL 支持上传图片作为图标。

#### Scenario: 上传

- **WHEN** 管理员上传图片附件并提交
- **THEN** 服务器 `icon_url` 更新为存储地址

#### Scenario: 权限

- **WHEN** 非管理员提交
- **THEN** 返回 403

#### Scenario: 类型

- **WHEN** 附件不是图片或不属于上传者
- **THEN** 返回 404

#### Scenario: 移除

- **WHEN** 管理员移除图标
- **THEN** `icon_url` 清空并广播服务器更新

#### Scenario: 空值

- **WHEN** 未上传图标
- **THEN** 客户端使用首字符徽标

### Requirement: 服务器横幅上传

服务器 SHALL 支持上传图片作为横幅。

#### Scenario: 上传

- **WHEN** 管理员上传图片附件
- **THEN** `banner_url` 更新为存储地址

#### Scenario: 类型

- **WHEN** 附件不是图片或不属于上传者
- **THEN** 返回 404

#### Scenario: 移除

- **WHEN** 管理员移除横幅
- **THEN** URL 清空并广播服务器更新

#### Scenario: 空值

- **WHEN** 未上传横幅
- **THEN** 客户端显示占位

### Requirement: 审计目标记录

审计条目 SHALL 在关键操作中记录关联目标 ID。

#### Scenario: 角色操作

- **WHEN** 创建/更新/删除角色或授予角色
- **THEN** 审计 target 为对应角色或成员 ID

#### Scenario: 成员操作

- **WHEN** 修改昵称、禁言、踢出、封禁或解封
- **THEN** 审计 target 为成员 ID

#### Scenario: 自我角色

- **WHEN** 领取或取消自我角色
- **THEN** 审计 target 为角色 ID

#### Scenario: 兼容

- **WHEN** 操作没有关联目标
- **THEN** target 为空字符串

### Requirement: 频道审计目标

频道与分类操作 SHALL 写入审计目标。

#### Scenario: 创建

- **WHEN** 创建分类或频道
- **THEN** target 为新对象 ID

#### Scenario: 更新

- **WHEN** 重命名分类/频道或更新主题、慢速模式
- **THEN** target 为对象 ID

#### Scenario: 删除

- **WHEN** 删除分类或频道
- **THEN** target 为删除前对象 ID

### Requirement: 发现页收藏同步

服务端 SHALL 按用户保存发现页收藏。

#### Scenario: 列表

- **WHEN** 用户请求收藏
- **THEN** 返回按收藏时间倒序的服务器 ID

#### Scenario: 新增

- **WHEN** 用户收藏已存在服务器
- **THEN** 幂等保存

#### Scenario: 删除

- **WHEN** 用户取消收藏
- **THEN** 删除记录，不存在时也返回成功

#### Scenario: 不存在服务器

- **WHEN** 收藏不存在的服务器
- **THEN** 返回 404

### Requirement: 翻译目标同步

服务端 SHALL 按用户保存翻译目标语言。

#### Scenario: 读取

- **WHEN** 用户请求翻译目标
- **THEN** 返回已保存代码或空字符串

#### Scenario: 更新

- **WHEN** 用户设置受支持语言
- **THEN** 持久化并返回该代码

#### Scenario: 非法语言

- **WHEN** 提交不支持代码
- **THEN** 返回 400

### Requirement: 自动翻译目标同步

服务端 SHALL 接受并保存 `auto` 翻译目标。

#### Scenario: 设置 auto

- **WHEN** 用户提交 auto
- **THEN** 保存并返回 auto

### Requirement: 翻译隐藏原文同步

服务端 SHALL 按用户保存隐藏原文开关。

#### Scenario: 读取

- **WHEN** 请求翻译偏好
- **THEN** 返回 target 与 hide_original

#### Scenario: 只更新开关

- **WHEN** 提交 hide_original
- **THEN** target 保持不变

#### Scenario: 只更新目标

- **WHEN** 提交 target
- **THEN** hide_original 保持不变

### Requirement: 服务器文件夹同步

用户 SHALL 能按账号保存服务器文件夹。

#### Scenario: 新建

- **WHEN** 提交合法名称
- **THEN** 返回新文件夹并持久化

#### Scenario: 重名

- **WHEN** 名称与已有文件夹重复
- **THEN** 返回 409

#### Scenario: 成员

- **WHEN** 提交当前用户已加入的服务器 ID
- **THEN** 保存到该文件夹并从其它文件夹移除

#### Scenario: 未加入的服务器

- **WHEN** 提交不存在或未加入的服务器 ID
- **THEN** 返回 400

#### Scenario: 隔离

- **WHEN** 修改他人文件夹
- **THEN** 返回 404

#### Scenario: 折叠

- **WHEN** 提交 collapsed
- **THEN** 保存折叠状态

#### Scenario: 删除

- **WHEN** 删除文件夹
- **THEN** 文件夹消失，服务器回到未分组

### Requirement: 服务器文件夹排序

用户 SHALL 能整体调整服务器文件夹顺序。

#### Scenario: 提交完整顺序

- **WHEN** 提交包含全部文件夹 ID 的顺序
- **THEN** position 按顺序重写并返回新列表

#### Scenario: 缺项

- **WHEN** 提交顺序缺少任一文件夹
- **THEN** 返回 400

#### Scenario: 重复或无效

- **WHEN** 顺序包含重复或他人文件夹 ID
- **THEN** 返回 400

#### Scenario: 成员顺序

- **WHEN** 以新顺序提交 server_ids
- **THEN** 重新读取保持该顺序

### Requirement: 好友备注

用户 SHALL 能为好友保存仅自己可见的备注。

#### Scenario: 保存

- **WHEN** 对好友提交非空备注
- **THEN** 返回去除首尾空白后的备注并持久化

#### Scenario: 更新

- **WHEN** 再次提交备注
- **THEN** 覆盖原备注

#### Scenario: 清除

- **WHEN** 提交空备注
- **THEN** 删除记录并返回空字符串

#### Scenario: 非好友

- **WHEN** 对非好友提交备注
- **THEN** 返回 404

#### Scenario: 长度

- **WHEN** 备注超过 256 字符
- **THEN** 返回 422

#### Scenario: 隐私

- **WHEN** 查询备注列表
- **THEN** 只返回当前用户自己的记录

#### Scenario: 多端

- **WHEN** 备注变更
- **THEN** 推送 `FRIEND_NOTE_UPDATE`

### Requirement: 服务器文件夹颜色

服务端 SHALL 为每个文件夹保存颜色。

#### Scenario: 默认

- **WHEN** 新建文件夹未提交颜色
- **THEN** 颜色为 #5865F2

#### Scenario: 指定颜色

- **WHEN** 新建或修改提交 0–0xFFFFFF
- **THEN** 保存并返回该颜色

#### Scenario: 非法颜色

- **WHEN** 提交负值或超过 0xFFFFFF
- **THEN** 返回 422

#### Scenario: 读取

- **WHEN** 列出文件夹
- **THEN** 返回颜色

### Requirement: 好友页搜索

客户端 SHALL 在好友页提供按名称或活动状态搜索好友与请求的过滤入口。

#### Scenario: 按名称或活动过滤

- **WHEN** 用户在好友页搜索框输入关键字
- **THEN** 在线/离线与全部好友按名称或活动状态（不区分大小写）过滤，分组计数同步更新

#### Scenario: 请求与屏蔽过滤

- **WHEN** 用户处于待处理或已屏蔽标签并输入关键字
- **THEN** 收到的请求、发出的请求与屏蔽名单只显示名称匹配项，操作仍作用于正确对象

#### Scenario: 无匹配与清空

- **WHEN** 关键字无匹配或搜索框清空
- **THEN** 无匹配时显示「没有匹配的好友」或对应空态；清空后恢复展示全部内容
