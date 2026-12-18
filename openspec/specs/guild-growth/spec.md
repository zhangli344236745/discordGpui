# guild-growth Specification

## Purpose

定义服务器增长与活跃相关能力：邀请加入、欢迎屏幕与规则同意、日程活动与报名、加成等级。它覆盖新成员从邀请到首屏引导、以及老成员参与活动和加成的完整链路。

## Requirements

### Requirement: 邀请的创建与生命周期

系统 SHALL 允许具备 `CREATE_INVITE` 的用户为频道创建邀请码。邀请 MUST 记录 `max_uses`、`expires_at`、`uses` 与 `revoked`；创建者或具备 `MANAGE_SERVER` 的用户可撤销。邀请码 MUST 全局唯一。

#### Scenario: 创建邀请

- **WHEN** 成员为文字频道创建邀请并指定 7 天有效、最多 10 次
- **THEN** 返回唯一 `code` 与完整失效条件，列表中出现该邀请

#### Scenario: 撤销邀请

- **WHEN** 创建者撤销自己的邀请
- **THEN** `revoked=true`，后续解析与接受均失败

#### Scenario: 无权限创建

- **WHEN** 无 `CREATE_INVITE` 的成员创建邀请
- **THEN** 系统返回 403 `MISSING_PERMISSION`

### Requirement: 邀请解析与接受

系统 SHALL 在解析邀请时返回服务器名、成员数、在线数与邀请状态。接受邀请 MUST 在单个事务内校验有效期/次数/封禁状态、创建成员关系并递增 `uses`；重复加入 MUST 幂等成功。

#### Scenario: 解析有效邀请

- **WHEN** 用户请求 `GET /invites/{code}`
- **THEN** 返回服务器预览与 `valid=true`，不要求已加入服务器

#### Scenario: 接受邀请

- **WHEN** 未加入且未被封禁的用户接受有效邀请
- **THEN** 创建成员关系、`uses` 加一，返回服务器详情与欢迎屏幕配置

#### Scenario: 次数耗尽

- **WHEN** 邀请 `uses` 已达 `max_uses`
- **THEN** 解析返回 `valid=false`，接受返回 404 `NOT_FOUND`

#### Scenario: 重复接受

- **WHEN** 已是成员的用户再次接受同一邀请
- **THEN** 返回成功且不重复增加 `uses`

### Requirement: 欢迎屏幕配置与同意

系统 SHALL 为每个服务器维护欢迎屏幕（标题、介绍、规则、推荐频道、是否强制同意）。推荐频道 MUST 只包含当前存在的文字频道。`require_rules=true` 时，未同意的成员 MUST 被标记为待引导。

#### Scenario: 读取欢迎配置

- **WHEN** 成员请求 `GET /servers/{id}/welcome`
- **THEN** 返回标题、介绍、按 position 排序的规则与推荐频道

#### Scenario: 同意规则

- **WHEN** 成员同意全部规则并选择推荐频道
- **THEN** 写入 `welcome_accepts` 并返回所选频道；重复同意只更新时间

#### Scenario: 未同意状态

- **WHEN** 未同意规则的成员请求 `GET /servers/{id}/welcome/state`
- **THEN** 返回 `accepted=false`，客户端据此自动弹出欢迎屏幕

#### Scenario: 编辑欢迎配置

- **WHEN** 无 `MANAGE_SERVER` 的用户调用 `PATCH /servers/{id}/welcome`
- **THEN** 系统返回 403 `MISSING_PERMISSION`

### Requirement: 日程活动的状态与报名

系统 SHALL 支持服务器活动的创建、编辑、删除与报名。活动状态 MUST 由 `starts_at` 与 `duration_minutes` 推导为 `upcoming/live/ended`；报名 MUST 幂等，取消后从名单移除。

#### Scenario: 状态推导

- **WHEN** 当前时间早于 `starts_at`
- **THEN** 活动状态为 `upcoming`；处于区间内为 `live`；超过结束时间为 `ended`

#### Scenario: 报名与取消

- **WHEN** 成员对活动报名，随后取消报名
- **THEN** 第一次写入报名记录，第二次删除记录，名单与计数同步变化

#### Scenario: 删除活动

- **WHEN** 创建者或 `MANAGE_SERVER` 删除活动
- **THEN** 活动与其全部报名记录被删除，并广播 `EVENT_DELETE`

#### Scenario: 无权限创建

- **WHEN** 普通成员创建活动
- **THEN** 系统返回 403 `MISSING_PERMISSION`

### Requirement: 加成状态与撤销

系统 SHALL 按 `BOOST_TIERS = [2, 7, 14]` 计算加成次数、等级、下一档差额与进度。加成/撤销 MUST 幂等，并在成功后写入审核日志与广播 `BOOST_UPDATE`。

#### Scenario: 加成

- **WHEN** 成员首次为本服务器加成
- **THEN** 写入 `boosts`，等级按新次数重算，返回加成者列表与进度

#### Scenario: 撤销

- **WHEN** 加成者撤销自己的加成
- **THEN** 记录被删除，等级下降，进度重算

#### Scenario: 进度区间

- **WHEN** 服务器有 8 次加成（等级 2）
- **THEN** 进度按 7→14 区间计算，`remaining=6`，而不是按 0→14 计算

#### Scenario: 订阅计费

- **WHEN** 调用 `POST /servers/{id}/boost/subscribe`
- **THEN** Demo 阶段返回 501 `NOT_IMPLEMENTED`，不产生计费记录

### Requirement: 服务器发现标签与分页

探索接口 MUST 支持按标签过滤、成员数/创建时间排序与 offset/limit 分页；客户端 SHALL 加载真实公开服务器并支持加载更多。

#### Scenario: 标签过滤

- **WHEN** 用户按标签「游戏」筛选
- **THEN** 返回分类为游戏或标签包含游戏的公开服务器

#### Scenario: 排序

- **WHEN** 请求 `sort=new`
- **THEN** 按创建时间从新到旧返回

#### Scenario: 分页

- **WHEN** 请求 `limit=20&offset=20`
- **THEN** 返回下一页数据，客户端追加而不是替换

#### Scenario: 加入服务器

- **WHEN** 用户点击未加入服务器
- **THEN** 调用服务端加入接口，刷新结构并进入欢迎屏幕

#### Scenario: 展示标签

- **WHEN** 服务器配置了标签
- **THEN** 探索卡片显示标签列表

#### Scenario: 离线回退

- **WHEN** 客户端离线
- **THEN** 仍展示种子探索数据并可本地加入演示服务器

### Requirement: 邀请增长分析

系统 SHALL 记录成员通过邀请首次加入的事件，并向 `MANAGE_SERVER` 提供累计、去重与近 7 天增长。

#### Scenario: 首次接受邀请

- **WHEN** 新成员通过邀请码加入服务器
- **THEN** 新增一条 invite_use，邀请 `uses` 加一

#### Scenario: 重复接受

- **WHEN** 已是成员的用户的再次接受同一邀请
- **THEN** 不新增 invite_use，分析总数不变

#### Scenario: 汇总数据

- **WHEN** 管理员请求邀请分析
- **THEN** 返回累计加入、去重用户与近 7 天数量

#### Scenario: 邀请码表现

- **WHEN** 分析包含多条邀请
- **THEN** 每条返回加入次数、去重用户、创建者与最近加入时间

#### Scenario: 无权限

- **WHEN** 非管理员请求邀请分析
- **THEN** 返回 403

#### Scenario: 客户端展示

- **WHEN** 管理员打开邀请设置页
- **THEN** 显示增长汇总与邀请码表现，空记录给出提示

### Requirement: 邀请排行榜

邀请分析 SHALL 返回按邀请创建者聚合的排行榜，客户端 MUST 展示前 5 名。

#### Scenario: 单创建者

- **WHEN** 某成员创建的邀请带来 1 名新成员
- **THEN** 排行榜首名为该成员，加入 1、去重用户 1

#### Scenario: 排序

- **WHEN** 多个创建者有不同加入人数
- **THEN** 按加入人数降序，其次去重用户数

#### Scenario: 空数据

- **WHEN** 服务器没有邀请使用记录
- **THEN** 排行榜为空数组，客户端显示占位提示

#### Scenario: 兼容旧字段

- **WHEN** 客户端读取邀请分析
- **THEN** 原有 total_joins / unique_users / invites 字段保持可用

### Requirement: 服务器发现页审核

服务器 SHALL 经平台管理员审核后才能出现在发现页。

#### Scenario: 提交审核

- **WHEN** 所有者简介 ≥20 字并提交
- **THEN** 状态变为 `pending`，发现页仍不展示

#### Scenario: 审核通过

- **WHEN** 平台管理员通过
- **THEN** 状态变为 `approved`，服务器出现在发现页

#### Scenario: 审核拒绝

- **WHEN** 平台管理员拒绝并填写原因
- **THEN** 状态变为 `rejected`，所有者收到通知，可修改后重提

#### Scenario: 拒绝缺少原因

- **WHEN** 拒绝时未填写意见
- **THEN** 返回 400

#### Scenario: 撤回

- **WHEN** 所有者撤回上架
- **THEN** 状态变为 `draft` 且从发现页移除

#### Scenario: 非管理员审核

- **WHEN** 非平台管理员访问审核队列或审核接口
- **THEN** 返回 403

#### Scenario: 旧公开服务器

- **WHEN** 升级前服务器已公开
- **THEN** 迁移后标记为已通过

### Requirement: 发现页个性化推荐

发现页 SHALL 根据用户已加入服务器推荐未加入的公开服务器。

#### Scenario: 分类兴趣

- **WHEN** 用户加入了「游戏」分类服务器
- **THEN** 其他「游戏」服务器获得更高排序与对应理由

#### Scenario: 标签相似

- **WHEN** 候选与已加入服务器共享标签
- **THEN** 候选获得加分

#### Scenario: 排除已加入

- **WHEN** 服务器已在用户服务器列表
- **THEN** 不出现在推荐中

#### Scenario: 无人兴趣

- **WHEN** 用户没有已加入服务器
- **THEN** 按成员规模返回热门社区

#### Scenario: 数量限制

- **WHEN** 请求 `limit`
- **THEN** 最多返回该数量，范围 1–20

#### Scenario: 客户端加入

- **WHEN** 点击推荐卡片加入
- **THEN** 加入服务器并刷新推荐与目录

### Requirement: 加入前服务器详情预览

发现页 SHALL 在加入前展示服务器详情。

#### Scenario: 预览已上架服务器

- **WHEN** 请求已通过审核的公开服务器详情
- **THEN** 返回所有者、成员数、分类频道与欢迎规则

#### Scenario: 未上架服务器

- **WHEN** 请求未审核或未公开服务器
- **THEN** 返回 404

#### Scenario: 加入状态

- **WHEN** 用户已是成员
- **THEN** 详情返回 `joined=true`

#### Scenario: 客户端预览

- **WHEN** 点击卡片「预览」
- **THEN** 展开详情卡片并可加入或关闭

#### Scenario: 加入后刷新

- **WHEN** 从详情加入服务器
- **THEN** 关闭详情并刷新推荐与目录

### Requirement: 试读频道与成员预览

发现页详情 SHALL 展示服务器试读频道与成员预览。

#### Scenario: 设置试读频道

- **WHEN** 所有者选择本服文本频道
- **THEN** 详情返回该频道与最近 10 条消息

#### Scenario: 非法频道

- **WHEN** 选择非本服或非文本频道
- **THEN** 返回 400

#### Scenario: 关闭试读

- **WHEN** 所有者关闭试读频道
- **THEN** 详情不再返回频道与消息

#### Scenario: 成员预览

- **WHEN** 请求详情
- **THEN** 返回最多 8 名成员的显示名、颜色与 Bot 标记

#### Scenario: 未上架服务器

- **WHEN** 服务器未通过审核
- **THEN** 详情不可访问

### Requirement: 活动频道联动

客户端 SHALL 保留活动绑定的频道标识，并允许从进行中的活动卡片一键加入绑定的语音或 Stage 频道。

#### Scenario: 同步活动频道标识

- **WHEN** 客户端从服务端同步活动列表
- **THEN** 活动保留 `channel_id`，并按该标识解析所属服务器内的频道名称与类型

#### Scenario: 进行中活动加入语音频道

- **WHEN** 用户点击进行中且绑定语音频道的活动的「加入活动频道」
- **THEN** 客户端切换到对应服务器与频道，并在尚未连接该频道时加入语音房间

#### Scenario: 已连接时幂等

- **WHEN** 用户已连接该活动绑定的语音频道后再次点击「加入活动频道」
- **THEN** 不重复切换或离开当前语音连接

#### Scenario: 进行中 Stage 活动

- **WHEN** 在线状态下加入绑定 Stage 频道的活动
- **THEN** 客户端加入该 Stage 听众并刷新 Stage 状态

#### Scenario: 不可加入的活动

- **WHEN** 活动尚未开始/已结束、绑定文字或论坛频道，或无法定位绑定频道
- **THEN** 活动卡片不显示可用加入动作，直接调用时写活动提示且不加入语音

### Requirement: 活动落地频道真实选择

客户端创建活动时 SHALL 从当前服务器的真实频道列表选择落地频道，而不是使用固定演示频道名。

#### Scenario: 频道列表来源

- **WHEN** 打开活动创建表单
- **THEN** 落地频道候选为当前服务器按顺序排列的文字/语音/Stage 频道，不包含论坛频道

#### Scenario: 默认落地频道

- **WHEN** 当前服务器存在语音或 Stage 频道
- **THEN** 默认落地频道为第一个语音/Stage 频道；否则为第一个可用频道

#### Scenario: 循环切换真实频道

- **WHEN** 用户点击落地频道选择按钮
- **THEN** 在当前服务器候选频道中循环切换，并显示对应频道类型图标与名称

#### Scenario: 创建校验

- **WHEN** 当前服务器没有可用频道或所选频道已失效
- **THEN** 不创建活动并提示「当前服务器没有可用频道」；有效选择时在线创建绑定真实 `channel_id`，离线创建写入真实频道名

### Requirement: 活动编辑与我发起的筛选

客户端 SHALL 允许活动发起人编辑未结束的活动，并在日程面板按「我发起的」筛选。

#### Scenario: 编辑入口

- **WHEN** 当前用户是活动发起人且活动未结束
- **THEN** 活动卡片显示「编辑」按钮；非发起人或已结束活动不显示

#### Scenario: 表单回填

- **WHEN** 用户点击「编辑」
- **THEN** 创建表单展开并回填标题、描述、分类、真实落地频道、开始时间偏移与时长，提交按钮显示「保存活动」

#### Scenario: 在线保存成功

- **WHEN** 在线状态下提交合法编辑
- **THEN** 调用 `PATCH /events/{id}` 更新标题、描述、分类、落地频道、开始时间与时长，成功后关闭表单、提示「活动已更新」并刷新活动列表

#### Scenario: 在线保存失败

- **WHEN** 服务端拒绝或网络失败
- **THEN** 表单保持打开并显示失败提示，不丢失已填内容

#### Scenario: 离线本地编辑

- **WHEN** 离线/演示模式下保存编辑
- **THEN** 本地活动字段更新并提示已更新，发起人与报名信息保留

#### Scenario: 我发起的筛选

- **WHEN** 用户选择「我发起的」筛选
- **THEN** 只显示发起人匹配当前用户（你/显示名/用户名）的活动，并显示对应计数

#### Scenario: 服务端开始时间同步

- **WHEN** 客户端同步在线活动
- **THEN** 依据 `starts_at` 计算准确的相对开始分钟数，编辑回填与状态推导保持一致

### Requirement: 活动表单取消与删除确认

客户端 SHALL 为活动表单提供取消入口，并在删除活动前要求确认。

#### Scenario: 取消创建或编辑

- **WHEN** 用户点击活动表单的「取消」
- **THEN** 表单关闭、标题与描述草稿清空并退出编辑状态，不修改任何活动

#### Scenario: 删除确认

- **WHEN** 用户点击未结束活动的删除按钮
- **THEN** 卡片内展开「确定删除该活动？」确认条，只有点击确认删除才请求或执行删除

#### Scenario: 取消删除

- **WHEN** 用户在确认条点击「取消」或关闭日程面板
- **THEN** 清除确认状态，活动保持不变

#### Scenario: 删除权限不足

- **WHEN** 在线删除返回 403
- **THEN** 清除确认状态并提示「只有活动发起人或管理员可以删除活动」

### Requirement: 活动批量管理与批量导出

客户端 SHALL 在日程面板提供批量选择模式，支持批量导出当前活动为 CSV。

#### Scenario: 进入与退出批量模式

- **WHEN** 用户点击「批量管理」
- **THEN** 卡片显示勾选框与批量工具条；再次点击或关闭日程面板时退出并清空选择

#### Scenario: 勾选与全选

- **WHEN** 用户在批量模式下勾选活动或点击「全选」
- **THEN** 选择集更新，工具条显示已选数量；「全选」只选择当前筛选列表中的活动

#### Scenario: 批量导出 CSV

- **WHEN** 用户点击「导出 CSV」
- **THEN** 有勾选时导出所选活动，否则导出当前筛选可见活动；CSV 含标题、描述、分类、频道、发起人、状态、时间、时长、报名与签到人数并对特殊字符转义

### Requirement: 活动批量删除

客户端 SHALL 允许在批量模式下两步确认后删除所选活动。

#### Scenario: 删除确认

- **WHEN** 用户点击「删除所选」且选择集非空
- **THEN** 工具条进入确认态，只有点击「确认删除」才执行删除

#### Scenario: 在线批量删除

- **WHEN** 确认删除所选活动且在线
- **THEN** 客户端逐个调用 `DELETE /events/{id}`；成功的活动从选择集移除并刷新列表，部分失败时提示成功数与首个错误

#### Scenario: 离线批量删除

- **WHEN** 确认删除且处于离线/演示模式
- **THEN** 直接从本地列表移除所选活动并提示已删除数量

#### Scenario: 权限不足

- **WHEN** 批量删除中服务端返回 403
- **THEN** 提示「只有活动发起人或管理员可以删除活动」

### Requirement: 活动个人提醒预设

已报名成员 SHALL 能在活动卡片选择提前 5 分钟、15 分钟、1 小时或 2 小时提醒，或关闭提醒；服务端 MUST 在进入所选提醒窗口后投递一次提醒通知并保持幂等。

#### Scenario: 提醒预设

- **WHEN** 用户已报名一个即将开始的活动
- **THEN** 活动卡片显示提前 5 分钟 / 15 分钟 / 1 小时 / 2 小时 / 不提醒五个选项，当前选择高亮

#### Scenario: 修改提醒时间

- **WHEN** 用户选择新的提醒预设
- **THEN** 在线保存到服务端并重置已投递标记，离线更新本地活动提醒字段

#### Scenario: 两小时提醒窗口

- **WHEN** 活动距离开始超过 2 小时，或刚进入提前 2 小时窗口
- **THEN** 前者不投递提醒，后者投递一次「活动提醒」通知且再次扫描不重复投递

### Requirement: 活动提醒自定义分钟数

客户端 SHALL 展示预设之外的活动提醒分钟数，并允许已报名成员按 5 分钟步进微调提醒时间。

#### Scenario: 自定义提醒展示

- **WHEN** 已报名活动当前提醒分钟数为 30（不在 5/15/60/120/0 预设中）
- **THEN** 活动卡片显示选中的自定义项「提前 30 分钟」（英文界面 `30 min before`）

#### Scenario: 微调提醒时间

- **WHEN** 用户点击「+5」或「−5」
- **THEN** 提醒分钟数按 5 分钟增减并保留在 0–1440 范围内，在线调用 RSVP 保存，离线更新本地活动

#### Scenario: 边界钳制

- **WHEN** 当前提醒为 0 时点击「−5」，或 1440 时点击「+5」
- **THEN** 结果分别保持 0 与 1440，不发送无变化的保存请求
