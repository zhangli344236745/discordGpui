# client-server-content Specification

## Purpose

定义服务器设置、成员治理、内容工具与检索通知在客户端上的真实写路径，保证界面显示的权限、列表与计数都以服务端结果为准。

## Requirements

### Requirement: 服务器设置与模板

服务器设置页 SHALL 通过 `/servers` CRUD、`/templates`、`/templates/apply`、`/order` 修改名称、简介、徽标色、模板与排序。成功后 MUST 以响应更新本地状态；失败 MUST 保留原值并提示原因。

#### Scenario: 修改服务器简介

- **WHEN** 管理员保存简介
- **THEN** 概览与服务器头部立即显示新简介，刷新后仍保持

#### Scenario: 重名

- **WHEN** 创建服务器时名称与已有服务器重复
- **THEN** 显示 409 提示，不创建本地服务器

#### Scenario: 模板应用

- **WHEN** 管理员选择模板并应用
- **THEN** 分类/频道/欢迎配置按模板重建，界面同步刷新

### Requirement: 成员、角色与权限矩阵

客户端 SHALL 通过成员/角色/权限/频道覆盖/封禁端点执行管理操作。所有写操作 MUST 先按本地权限隐藏或禁用入口，但仍以服务端 403 为准；收到后 MUST 回滚并提示缺少的权限。

#### Scenario: 无权限入口

- **WHEN** 当前用户没有 `MANAGE_ROLES`
- **THEN** 角色页保存按钮禁用并显示原因

#### Scenario: 服务端拒绝

- **WHEN** 用户绕过本地限制提交角色修改，服务端返回 403
- **THEN** 界面回滚到修改前状态并提示缺少的权限位

#### Scenario: 频道覆盖生效

- **WHEN** 管理员 deny 某角色 `VIEW_CHANNEL`
- **THEN** 具有该角色的成员下次刷新/收到 `PERMISSIONS_UPDATE` 后看不到该频道

### Requirement: 邀请与加入

客户端 SHALL 创建、列出、撤销、预览与接受邀请。邀请列表 MUST 显示过期/用尽/已撤销状态；接受被封禁的邀请 MUST 显示服务端错误，不加入服务器。

#### Scenario: 创建邀请

- **WHEN** 用户选择有效期与次数上限
- **THEN** 返回邀请码并出现在邀请管理列表，可复制

#### Scenario: 接受邀请

- **WHEN** 用户打开有效邀请链接并接受
- **THEN** 服务器出现在侧栏，欢迎屏幕按配置弹出

#### Scenario: 失效邀请

- **WHEN** 邀请已过期或用尽
- **THEN** 预览显示失效原因，接受按钮禁用

### Requirement: 审核与自动审核

客户端 SHALL 管理自动审核规则并查看审核日志。规则保存后 MUST 立即影响后续发送；日志 MUST 支持类别筛选与游标加载，清空仅 owner 可见。

#### Scenario: 新增拦截规则

- **WHEN** 管理员保存 block 关键词规则
- **THEN** 之后发送命中词返回错误提示，消息不出现在频道

#### Scenario: 审核日志筛选

- **WHEN** 管理员选择「角色」类别
- **THEN** 列表只显示角色类日志，滚动可加载更早记录

### Requirement: 内容工具

客户端 SHALL 支持论坛帖子/回帖/置顶/锁定、投票、话题、日程报名、欢迎屏幕、加成与书签的端点调用。锁定帖子 MUST 隐藏回帖输入；投票结束后 MUST 禁止改票；这些状态以服务端响应或事件为准。

#### Scenario: 锁定帖子

- **WHEN** 版主锁定帖子并收到更新
- **THEN** 所有客户端隐藏回帖输入，尝试回帖显示无权限

#### Scenario: 投票结束

- **WHEN** 发起人结束投票
- **THEN** 选项变为只读，结果保留并显示已结束

#### Scenario: 加成

- **WHEN** 用户点击加成
- **THEN** 侧栏加成条与设置页等级同步更新，撤销后回落

### Requirement: 搜索与通知

客户端 SHALL 调用 `/search`、频道内搜索与 `/search/suggest`，并把结果跳转到正确会话；通知页 SHALL 使用 `/notifications` 与 `/read`，未读数来自 `/unread-counts`。搜索 MUST 只展示后端返回的可见结果。

#### Scenario: 搜索跳转

- **WHEN** 用户点击跨频道搜索结果
- **THEN** 客户端切换到目标服务器/频道并定位到该消息 id

#### Scenario: 标记通知已读

- **WHEN** 用户点击收件箱通知
- **THEN** 调用已读接口，角标按服务端结果减少

#### Scenario: 无权结果

- **WHEN** 用户已失去某频道查看权限
- **THEN** 搜索与通知中不再出现该频道内容

### Requirement: 分页与增量加载

消息、帖子、审核日志、通知与搜索结果 MUST 使用游标分页。用户滚动到顶部/底部时加载更多，不得重复插入同一 id，也不得因加载失败清空已有列表。

#### Scenario: 加载更早消息

- **WHEN** 用户滚动到消息列表顶部
- **THEN** 请求 `before` 游标并前插更早消息，顺序正确

#### Scenario: 加载失败

- **WHEN** 分页请求失败
- **THEN** 保留已有消息并显示可重试提示

### Requirement: 频道收藏

客户端 SHALL 支持收藏服务器频道并在侧栏置顶展示。

#### Scenario: 收藏

- **WHEN** 在频道菜单点击「收藏频道」
- **THEN** 侧栏「收藏」区出现该频道

#### Scenario: 取消

- **WHEN** 点击「取消收藏频道」
- **THEN** 从收藏区移除

#### Scenario: 展示

- **WHEN** 收藏频道有未读或静音
- **THEN** 收藏行同样显示角标与静音图标

#### Scenario: 导航

- **WHEN** 点击收藏的文字/语音频道
- **THEN** 与普通频道一致切换或加入语音

#### Scenario: 失败

- **WHEN** 同步失败
- **THEN** 回滚并在侧栏提示

#### Scenario: 离线

- **WHEN** 离线收藏/取消
- **THEN** 保留在本地快照

### Requirement: 收藏频道排序

客户端 SHALL 支持调整收藏频道顺序。

#### Scenario: 添加

- **WHEN** 收藏新频道
- **THEN** 追加到收藏末尾

#### Scenario: 上移下移

- **WHEN** 在频道菜单点击收藏上移/下移
- **THEN** 在该服务器收藏内交换位置并保存

#### Scenario: 侧栏顺序

- **WHEN** 展示收藏区
- **THEN** 按保存的顺序显示

#### Scenario: 部分重排

- **WHEN** 只提交当前服务器的收藏 ID
- **THEN** 服务端按提交顺序更新这些收藏

#### Scenario: 失败

- **WHEN** 排序同步失败
- **THEN** 恢复原顺序并提示

### Requirement: 模板设置与创建

客户端 SHALL 提供服务端模板的保存与使用入口。

#### Scenario: 保存模板

- **WHEN** 在「服务器模板」页填写名称/说明并保存
- **THEN** 列表出现该模板与分享码

#### Scenario: 复制

- **WHEN** 点击复制模板码
- **THEN** 分享码写入剪贴板

#### Scenario: 删除

- **WHEN** 删除模板
- **THEN** 列表移除且分享码失效

#### Scenario: 用码创建

- **WHEN** 新建服务器时填写模板码
- **THEN** 优先按该模板创建，忽略上方模板卡片

#### Scenario: 未联网

- **WHEN** 离线保存模板或用模板码创建
- **THEN** 提示需要联网且不发起请求

### Requirement: 模板码预览

客户端 SHALL 在新建服务器弹层预览模板码对应结构。

#### Scenario: 触发预览

- **WHEN** 输入模板码并点「预览模板」或按 Enter
- **THEN** 展示分类与频道结构

#### Scenario: 修改模板码

- **WHEN** 模板码变化
- **THEN** 清空旧预览

#### Scenario: 无效码

- **WHEN** 模板码不存在或已删除
- **THEN** 显示错误提示且不展示旧预览

#### Scenario: 离线

- **WHEN** 离线点击预览
- **THEN** 提示需要联网

### Requirement: 热门模板入口

客户端 SHALL 在新建服务器弹层展示热门模板。

#### Scenario: 打开弹层

- **WHEN** 在线打开新建服务器
- **THEN** 拉取并展示热门模板芯片

#### Scenario: 点击

- **WHEN** 点击热门模板
- **THEN** 填入模板码并展示结构预览

#### Scenario: 空目录

- **WHEN** 没有公开模板或离线
- **THEN** 隐藏该区域

### Requirement: 探索页模板目录

客户端 SHALL 在探索页提供模板目录。

#### Scenario: 切换模式

- **WHEN** 点击「模板」
- **THEN** 展示公开模板卡片

#### Scenario: 搜索

- **WHEN** 输入关键词
- **THEN** 按名称或说明过滤已加载模板

#### Scenario: 使用

- **WHEN** 点击「用模板创建」
- **THEN** 打开新建弹层并填入模板码、展示结构预览

#### Scenario: 空结果

- **WHEN** 没有匹配模板
- **THEN** 显示空状态与重试提示

#### Scenario: 加载

- **WHEN** 首次进入模板模式
- **THEN** 展示加载状态并拉取最多 50 条

### Requirement: 模板详情弹层

客户端 SHALL 在探索页展示模板结构详情。

#### Scenario: 打开

- **WHEN** 点击模板卡片「查看结构」
- **THEN** 拉取公开摘要并展示分类/频道

#### Scenario: 加载

- **WHEN** 详情请求进行中
- **THEN** 显示加载提示

#### Scenario: 失败

- **WHEN** 结构加载失败
- **THEN** 显示失败提示并保留模板基础信息

#### Scenario: 使用

- **WHEN** 在详情中点击「用模板创建」
- **THEN** 关闭详情并打开预填模板码的新建弹层

#### Scenario: 关闭

- **WHEN** 点击遮罩或关闭按钮
- **THEN** 关闭详情弹层

### Requirement: 模板应用选择器

客户端 SHALL 允许从模板详情把结构应用到已有服务器。

#### Scenario: 打开

- **WHEN** 在模板详情点击「应用到服务器」
- **THEN** 展示我加入的服务器列表

#### Scenario: 应用

- **WHEN** 点击某个服务器
- **THEN** 调用合并接口并显示结果

#### Scenario: 当前服务器

- **WHEN** 应用到当前服务器
- **THEN** 成功后刷新频道结构

#### Scenario: 失败

- **WHEN** 无管理权限或网络失败
- **THEN** 显示对应提示

### Requirement: 举报模板

客户端 SHALL 允许从模板详情举报。

#### Scenario: 打开

- **WHEN** 点击「举报模板」
- **THEN** 展示原因选项与补充说明输入

#### Scenario: 提交

- **WHEN** 选择原因并提交
- **THEN** 调用举报接口并显示成功提示

#### Scenario: 失败

- **WHEN** 离线或请求失败
- **THEN** 显示对应提示

### Requirement: 加入申请设置

客户端 SHALL 提供加入审批开关与申请处理页。

#### Scenario: 概览开关

- **WHEN** 在服务器概览切换「加入需要审批」
- **THEN** 保存并同步；失败回滚并提示

#### Scenario: 申请列表

- **WHEN** 打开「加入申请」
- **THEN** 展示待处理申请的用户与时间

#### Scenario: 通过/拒绝

- **WHEN** 点击通过或拒绝
- **THEN** 调用接口、刷新列表并提示结果

#### Scenario: 待审批加入

- **WHEN** 在探索页加入需要审批的服务器
- **THEN** 提示等待管理员审批且不跳转欢迎页

### Requirement: 邀请待审批提示

客户端 SHALL 在邀请加入返回 pending 时提示等待审批。

#### Scenario: 接受邀请

- **WHEN** 服务端返回 pending
- **THEN** 提示已提交加入申请且不跳转/不刷新成员结构

#### Scenario: 正常加入

- **WHEN** 服务端返回 server
- **THEN** 保持原有加入成功流程

### Requirement: 拒绝理由弹层

客户端 SHALL 在拒绝加入申请时允许填写理由。

#### Scenario: 打开

- **WHEN** 在加入申请页点击「拒绝」
- **THEN** 打开拒绝理由弹层，输入框为空

#### Scenario: 提交

- **WHEN** 点击拒绝或按 Enter
- **THEN** 携带理由调用拒绝接口、刷新列表并提示

#### Scenario: 冷却提示

- **WHEN** 被拒用户再申请触发 403
- **THEN** 提示中包含冷却等待时间

#### Scenario: 取消

- **WHEN** 点击遮罩/取消
- **THEN** 关闭弹层不提交

### Requirement: 模板统计展示

客户端 SHALL 在服务器模板页展示使用统计。

#### Scenario: 汇总

- **WHEN** 打开服务器模板页
- **THEN** 显示总使用次数与近 30 天次数

#### Scenario: 单模板

- **WHEN** 展开模板列表
- **THEN** 每个模板显示近 30 天次数与最近使用时间

#### Scenario: 无记录

- **WHEN** 模板从未使用
- **THEN** 显示「暂无使用记录」

#### Scenario: 统计失败

- **WHEN** 统计接口失败
- **THEN** 模板列表仍正常展示

### Requirement: 模板统计明细展示

客户端 SHALL 在模板页展示创建/应用次数与 Top 使用者。

#### Scenario: 有使用

- **WHEN** 总使用次数大于 0
- **THEN** 显示创建 X 次 · 应用 Y 次 · 常用使用者前 3 位

#### Scenario: 无使用

- **WHEN** 总使用次数为 0
- **THEN** 不显示明细行

### Requirement: 模板趋势柱状图

客户端 SHALL 在模板页展示 14 天使用趋势。

#### Scenario: 有使用记录

- **WHEN** 总使用次数大于 0
- **THEN** 显示 14 根高度按次数归一化的柱子

#### Scenario: 无使用日

- **WHEN** 某天没有使用
- **THEN** 该日显示灰色基线柱

#### Scenario: 无任何使用

- **WHEN** 总使用次数为 0
- **THEN** 不显示趋势图

### Requirement: 全部通过加入申请

客户端 SHALL 在加入申请页提供全部通过操作。

#### Scenario: 显示

- **WHEN** 待处理申请多于 1 条
- **THEN** 显示「全部通过」

#### Scenario: 执行

- **WHEN** 点击「全部通过」
- **THEN** 批量通过当前待处理申请并显示通过数量

#### Scenario: 刷新

- **WHEN** 批量处理成功
- **THEN** 刷新服务器结构、申请列表与角标

#### Scenario: 失败

- **WHEN** 请求失败
- **THEN** 显示批量处理失败提示

### Requirement: 加入申请分页加载

客户端 SHALL 分页加载加入申请。

#### Scenario: 首页

- **WHEN** 打开加入申请页
- **THEN** 加载前 20 条并显示总数

#### Scenario: 加载更多

- **WHEN** has_more 为 true 且点击「加载更多」
- **THEN** 追加下一页并按 ID 去重

#### Scenario: 角标总数

- **WHEN** 打开服务器设置
- **THEN** 使用分页接口 total 更新待处理角标

#### Scenario: 全部通过

- **WHEN** 仍有未加载页面
- **THEN** 不显示「全部通过」以免只处理已加载部分

### Requirement: 加入申请状态筛选

客户端 SHALL 支持按状态查看加入申请。

#### Scenario: 切换状态

- **WHEN** 点击待处理/已通过/已拒绝
- **THEN** 重新拉取对应状态的第一页并清空旧列表

#### Scenario: 历史展示

- **WHEN** 查看已通过或已拒绝
- **THEN** 显示状态文字，已拒绝记录显示拒绝理由

#### Scenario: 角标

- **WHEN** 查看非待处理状态
- **THEN** 待处理角标数量保持不变

#### Scenario: 全部通过

- **WHEN** 处于已通过/已拒绝或仍有未加载页
- **THEN** 不显示「全部通过」

### Requirement: 入群问题交互

客户端 SHALL 支持编辑多个入群问题，并在加入前逐题作答。

#### Scenario: 设置问题

- **WHEN** 在服务器概览添加或移除问题
- **THEN** 乐观更新本地列表并同步服务端，失败回滚并提示

#### Scenario: 发现页回答

- **WHEN** 加入带问题的审批服务器
- **THEN** 弹出回答弹层，提交后携带全部回答申请加入

#### Scenario: 无问题

- **WHEN** 服务器未设置问题
- **THEN** 保持原直接加入流程

#### Scenario: 查看回答

- **WHEN** 管理员查看加入申请
- **THEN** 显示全部问题与回答，未回答显示「未回答」占位

#### Scenario: 管理问题列表

- **WHEN** 在服务器概览查看入群问题
- **THEN** 显示当前问题列表与移除按钮；未满 3 个时提供输入框与「添加问题」，已满 3 个时不再显示输入框

#### Scenario: 添加或移除问题

- **WHEN** 管理员添加或移除问题
- **THEN** 校验非空与 200 字上限并同步服务端，失败回滚

#### Scenario: 发现页多题回答

- **WHEN** 加入开启审批且设置了多个问题的服务器
- **THEN** 弹层逐一显示问题并渲染对应数量的输入框（最多 3 个），提交全部回答

#### Scenario: 单题与旧数据回退

- **WHEN** 服务器只有旧字段 `join_question` 或客户端本地只有旧字段
- **THEN** 按单元素列表推导问题，单题弹层仍可正常提交

#### Scenario: 查看多题回答

- **WHEN** 管理员查看多题加入申请
- **THEN** 逐题显示带序号的问题与回答；回答列表缺失时仅首题回退 `answer`

### Requirement: 模板目录排序切换

客户端 SHALL 在探索页模板目录支持排序切换。

#### Scenario: 切换最新

- **WHEN** 点击「最新」
- **THEN** 清空旧列表并按 recent 重新拉取

#### Scenario: 切换热门

- **WHEN** 点击「热门」
- **THEN** 按 popular 重新拉取

#### Scenario: 趋势标签

- **WHEN** 模板页显示趋势图
- **THEN** 柱状图下方显示近 14 天起止日期

### Requirement: 语音频道人数上限界面

客户端 SHALL 展示并允许有权限的管理员编辑语音/Stage 频道人数上限。

#### Scenario: 频道菜单编辑

- **WHEN** 管理员右键语音/Stage 频道并点击「设置人数上限」
- **THEN** 打开弹层预填当前上限，可输入 0–99 并保存

#### Scenario: 非法输入

- **WHEN** 输入非整数或超出 0–99
- **THEN** 弹层保持打开并显示提示

#### Scenario: 保存失败回滚

- **WHEN** 保存人数上限的请求失败
- **THEN** 恢复原来的本地上限并提示错误

#### Scenario: 频道行展示

- **WHEN** 语音/Stage 频道人数上限大于 0
- **THEN** 侧栏与收藏行在该频道旁显示人数上限标签

### Requirement: 语音频道状态交互

客户端 SHALL 允许有权限的成员在频道菜单设置语音频道状态并在频道列表中展示。

#### Scenario: 打开设置弹层

- **WHEN** 成员右键语音/Stage 频道并点击「设置语音频道状态」
- **THEN** 打开弹层并预填当前状态

#### Scenario: 保存与清空

- **WHEN** 提交非空状态或留空保存
- **THEN** 乐观更新本地频道状态并调用服务端；留空清空状态

#### Scenario: 校验失败

- **WHEN** 输入超过 100 个字符或服务端保存失败
- **THEN** 本地提示错误；失败时回滚原状态并保留或恢复显示

#### Scenario: 状态展示

- **WHEN** 语音/Stage 频道状态非空
- **THEN** 侧栏与收藏频道行显示第二行状态，语音房间副标题也展示该状态
