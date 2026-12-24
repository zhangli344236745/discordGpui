# group-dm Specification

## Purpose

定义多人私信 v1：创建、列表/未读、文本消息、已读、typing 与历史分页，并与现有 1:1 私信共存。

## Requirements

### Requirement: 创建群组私信

系统 SHALL 允许用户选择 1–9 位成员创建群组（总人数 ≤10）；名称可空，空时自动生成。
创建后 MUST 向所有成员推送 `GROUP_DM_CREATE`。

#### Scenario: 创建成功

- **WHEN** 用户选择两位好友并创建
- **THEN** 返回群 id、成员列表与名称，三位成员都能在列表看到该群

#### Scenario: 无成员

- **WHEN** 未选择成员
- **THEN** 返回 400，不创建

#### Scenario: 超过上限

- **WHEN** 选择超过 9 位成员
- **THEN** 返回 400

#### Scenario: 非法成员

- **WHEN** member_ids 含不存在的用户
- **THEN** 返回 400

### Requirement: 群组列表与未读

系统 SHALL 返回当前用户的群组列表，含成员、未读数与最近消息摘要。

#### Scenario: 未读计数

- **WHEN** 其他成员发送一条消息且用户尚未读取
- **THEN** 列表 `unread` 增加，最近消息更新

#### Scenario: 标记已读

- **WHEN** 客户端调用 read（可指定 last_read_message_id）
- **THEN** 未读归零，后续消息重新计数

#### Scenario: 非成员

- **WHEN** 非成员请求群列表或消息
- **THEN** 返回 404

### Requirement: 群组文本消息

系统 SHALL 支持群组文本消息的发送与分页；`client_nonce` MUST 幂等，发送 MUST 受用户限流。

#### Scenario: 发送与回显

- **WHEN** 成员发送文本
- **THEN** 返回消息并推送给所有成员，发送者已读位置前移

#### Scenario: 幂等重试

- **WHEN** 同一 nonce 再次提交
- **THEN** 返回已有消息，不重复创建

#### Scenario: 历史分页

- **WHEN** 使用 before 拉取
- **THEN** 返回上一页并给出 `has_more`

### Requirement: 群组正在输入

系统 SHALL 向群内其他成员广播 typing，事件不持久化。

#### Scenario: 输入提示

- **WHEN** 成员在群内输入
- **THEN** 其他在线成员收到 `TYPING_START`，客户端仅当前群展示

### Requirement: 群组信息管理

系统 SHALL 支持群主改名、成员加人、群主移除成员、成员自己退出；总人数 MUST ≤10。
群主退出时 MUST 转移群主，空群 MUST 删除。

#### Scenario: 改名

- **WHEN** 群主修改群名
- **THEN** 所有成员收到更新，列表与标题显示新名称

#### Scenario: 非群主改名

- **WHEN** 普通成员尝试改名
- **THEN** 返回 404，不修改

#### Scenario: 加人

- **WHEN** 成员添加一位好友且未超上限
- **THEN** 新成员收到群更新并出现在列表

#### Scenario: 群主退出

- **WHEN** 群主退出且仍有其他成员
- **THEN** 群主转移给最早加入的成员，群保留

#### Scenario: 最后一人退出

- **WHEN** 最后一位成员退出
- **THEN** 群被删除

#### Scenario: 被移除

- **WHEN** 群主移除某成员
- **THEN** 该成员收到 `GROUP_DM_REMOVE`，列表移除该群

### Requirement: 群组附件

群组消息 SHALL 支持附件；发送 MUST 绑定本人已上传且未占用的附件，序列化 MUST 返回附件列表。

#### Scenario: 发送图片

- **WHEN** 成员发送带图片附件的群消息
- **THEN** 消息类型为 attachment，所有成员可看到附件卡与缩略图

#### Scenario: 仅附件

- **WHEN** 正文为空但带附件
- **THEN** 消息允许发送

#### Scenario: 非法附件

- **WHEN** 附件属于他人或已绑定
- **THEN** 忽略该附件，消息仍可发送（若无内容与附件则拒绝）

### Requirement: 群消息回应

群成员 SHALL 能对群消息添加/取消回应；消息序列化 MUST 返回每个回应的数量与当前用户状态。

#### Scenario: 添加回应

- **WHEN** 成员对群消息点 👍
- **THEN** 所有成员收到回应事件，消息显示 1 个 👍，操作者为选中态

#### Scenario: 取消回应

- **WHEN** 同一成员再次点击
- **THEN** 回应移除，其他成员同步

### Requirement: 群消息编辑与删除

作者 SHALL 能编辑群消息；作者或群主 SHALL 能删除。编辑 MUST 更新 `edited_at` 并保存旧正文，删除 MUST 通知所有成员；客户端 MUST 按权限展示删除入口。

#### Scenario: 编辑

- **WHEN** 作者修改正文
- **THEN** 其他成员收到更新，消息显示新正文与「已编辑」，旧正文进入历史

#### Scenario: 非作者编辑

- **WHEN** 其他成员尝试编辑
- **THEN** 返回 404

#### Scenario: 删除

- **WHEN** 作者或群主删除消息
- **THEN** 所有成员收到删除事件，消息从列表移除

#### Scenario: 查看编辑历史

- **WHEN** 成员打开已编辑消息的历史
- **THEN** 客户端拉取并倒序展示历次编辑前的正文与时间

#### Scenario: 历史上限

- **WHEN** 消息未被编辑
- **THEN** 历史接口返回空数组，菜单不显示「编辑历史」

#### Scenario: 群主删除入口

- **WHEN** 群主查看他人消息菜单
- **THEN** 显示「删除消息」；普通成员查看他人消息时不显示

#### Scenario: 非成员查看历史

- **WHEN** 非群成员请求编辑历史
- **THEN** 返回 404

### Requirement: 群消息回复

群消息 SHALL 支持回复；发送时携带 `reply_to`，客户端展示引用条。

#### Scenario: 回复群消息

- **WHEN** 成员回复某条群消息
- **THEN** 新消息带引用条，点击可定位原消息（同列表内）

### Requirement: 群消息通知

群消息 SHALL 为除作者外的成员创建通知，目标指向该群；点击通知 MUST 打开对应群聊。

#### Scenario: 新群消息

- **WHEN** 成员向群发送消息
- **THEN** 其他成员收到 `target_kind=group` 的通知，正文含作者与内容摘要

#### Scenario: 点击通知

- **WHEN** 用户点击群通知
- **THEN** 客户端切到该群并加载最近消息

#### Scenario: 自己发送

- **WHEN** 作者发送消息
- **THEN** 不为自己创建通知

### Requirement: 精确未读校准

客户端 SHALL 在收到非当前群消息时拉取单群摘要，用服务端未读覆盖本地值；MUST NOT 仅本地累加。

#### Scenario: 后台收到消息

- **WHEN** 用户不在该群，收到新消息事件
- **THEN** 客户端请求 `GET /group-dms/{id}` 并更新未读与最近消息

#### Scenario: 打开群

- **WHEN** 用户打开群
- **THEN** 调用 read 后摘要未读为 0

#### Scenario: 校准失败

- **WHEN** 摘要请求失败
- **THEN** 保留现有列表数据，不显示错误弹窗

### Requirement: 群组通话

系统 SHALL 支持群组语音/视频通话：成员可发起、加入、离开，发起人或群主可结束；同一群最多一个进行中通话。

#### Scenario: 发起通话

- **WHEN** 成员在群内点击语音/视频
- **THEN** 创建 active 通话、本人加入，其他成员收到 `GROUP_CALL_START` 与参与者列表

#### Scenario: 加入通话

- **WHEN** 其他成员点击加入
- **THEN** 返回 LiveKit token，参与者增加并广播更新

#### Scenario: 离开

- **WHEN** 成员离开
- **THEN** 从参与者移除；若无人剩余则通话结束并广播 END

#### Scenario: 结束权限

- **WHEN** 非发起人且非群主尝试结束
- **THEN** 返回 404

#### Scenario: 状态校准

- **WHEN** 打开群聊
- **THEN** 查询当前 active 通话并显示参与人数；无通话显示发起按钮

### Requirement: 群通话参与者管理

群通话发起人与群主 SHALL 能静音或移出其他参与者；参与者 SHALL 能上报并展示麦克风、摄像头与屏幕共享状态；被移出者 MUST 收到事件并断开连接。

#### Scenario: 静音参与者

- **WHEN** 发起人或群主对某参与者静音
- **THEN** 参与者 `muted` 置为 true，广播 `GROUP_CALL_UPDATE`，被静音端自动关闭麦克风

#### Scenario: 取消静音

- **WHEN** 发起人或群主取消静音
- **THEN** `muted` 置为 false 并广播更新，参与者可重新开麦

#### Scenario: 无权限

- **WHEN** 普通成员尝试静音或移出他人
- **THEN** 返回 404，状态不变

#### Scenario: 移出参与者

- **WHEN** 发起人或群主移出某参与者
- **THEN** 该参与者 `left_at` 置位，收到 `GROUP_CALL_KICKED`，客户端断开语音并提示

#### Scenario: 移出最后一人

- **WHEN** 移出后无其他参与者
- **THEN** 通话结束并广播 `GROUP_CALL_END`

#### Scenario: 上报媒体状态

- **WHEN** 已加入成员切换麦克风、摄像头或屏幕共享
- **THEN** 客户端上报 `mic/camera/screen`，广播更新后的参与者列表

#### Scenario: 未加入上报

- **WHEN** 群成员尚未加入通话就上报状态
- **THEN** 返回 404，通话状态不变

#### Scenario: 参与者状态展示

- **WHEN** 客户端展示参与者列表
- **THEN** 闭麦显示麦克风关闭图标，开摄像头显示视频图标，共享显示「共享中」；管理员静音优先展示

#### Scenario: 加入后校准

- **WHEN** 成员发起或加入通话
- **THEN** 客户端立即上报当前麦克风/摄像头/共享状态

### Requirement: 群通话邀请状态

系统 SHALL 为群通话记录每位成员的邀请状态：`pending`、`accepted`、`declined`、`timeout`；仅 pending 可被首次响应。

#### Scenario: 发起通话

- **WHEN** 成员发起群通话
- **THEN** 为其他群成员创建 pending 邀请，通话响应包含 `invites`

#### Scenario: 加入

- **WHEN** 被邀请成员加入通话
- **THEN** 其邀请状态置为 accepted 并成为参与者

#### Scenario: 拒绝

- **WHEN** 被邀请成员忽略邀请
- **THEN** 状态置为 declined，广播 `GROUP_CALL_UPDATE`

#### Scenario: 超时

- **WHEN** 邀请 45 秒未响应
- **THEN** 客户端提交 timeout，状态置为 timeout

#### Scenario: 已响应不覆盖

- **WHEN** 已 accepted 的成员再次提交拒绝
- **THEN** 状态保持 accepted，通话与参与者不变

### Requirement: 群消息历史批量序列化

群消息历史接口 MUST 批量加载作者、附件与回应，单页查询次数不得随消息条数线性增长。

#### Scenario: 拉取一页历史

- **WHEN** 成员请求 50 条群消息历史
- **THEN** 服务端以常数级查询完成作者、附件与回应组装

#### Scenario: 回应与附件完整

- **WHEN** 历史消息包含附件或多个回应
- **THEN** 返回结构与非批量实现一致，`me` 标记仍按查看者计算

#### Scenario: 查询回归

- **WHEN** 测试拉取 20 条群消息历史
- **THEN** SELECT 语句数量保持在阈值内，防止退回逐条查询

### Requirement: 群组列表批量汇总

群组列表接口 MUST 批量加载成员、未读与最后消息，查询次数不得随群数量线性增长。

#### Scenario: 拉取群列表

- **WHEN** 用户请求群组列表
- **THEN** 服务端以常数级查询返回每个群的成员、未读与最后消息

#### Scenario: 未读准确性

- **WHEN** 各群存在不同已读游标与新消息
- **THEN** 每个群的未读数与单群详情一致

#### Scenario: 最后消息

- **WHEN** 群内有文本、贴纸或空正文消息
- **THEN** 返回与单群实现相同的文案与时间

#### Scenario: 查询回归

- **WHEN** 测试拉取 6 个群的列表
- **THEN** SELECT 语句数量保持在阈值内

### Requirement: 群组公告

群组私信 SHALL 支持群公告；仅群主可设置或清空，所有成员 MUST 能看到最新公告。

#### Scenario: 群主设置公告

- **WHEN** 群主提交非空公告
- **THEN** 公告保存并在所有成员的群组摘要与聊天顶部展示

#### Scenario: 群主清空公告

- **WHEN** 群主提交空公告
- **THEN** 公告、更新人与更新时间被清空，横幅消失

#### Scenario: 非群主修改

- **WHEN** 非群主调用公告接口
- **THEN** 返回 404，公告保持不变

#### Scenario: 长度限制

- **WHEN** 公告超过 1000 字
- **THEN** 服务端返回校验错误

#### Scenario: 实时同步

- **WHEN** 群主保存公告
- **THEN** 在线成员通过 `GROUP_DM_UPDATE` 立即更新横幅，无需刷新

#### Scenario: 群组信息编辑

- **WHEN** 群主打开群组信息
- **THEN** 可编辑并保存公告；非群主只读

### Requirement: 群组成员角色

群组私信 SHALL 支持群主、管理员、成员三种角色；管理操作 MUST 按角色授权。

#### Scenario: 设置管理员

- **WHEN** 群主把普通成员设为管理员
- **THEN** 该成员角色变为 `admin`，所有成员收到更新

#### Scenario: 取消管理员

- **WHEN** 群主取消某成员的管理员角色
- **THEN** 该成员回到 `member`，失去管理权限

#### Scenario: 管理员管理群组

- **WHEN** 管理员修改群名、编辑公告或移除普通成员
- **THEN** 操作成功并广播给所有成员

#### Scenario: 管理员越权

- **WHEN** 管理员尝试移除群主、其他管理员或修改角色
- **THEN** 返回 404，目标成员保持不变

#### Scenario: 群主角色不可修改

- **WHEN** 群主尝试修改自己的角色
- **THEN** 返回 400 校验错误

#### Scenario: 普通成员

- **WHEN** 普通成员尝试改名、发公告、移除成员或设置角色
- **THEN** 返回 404

#### Scenario: 群主退出

- **WHEN** 群主主动退出且仍有其他成员
- **THEN** 最早加入的成员成为新群主

#### Scenario: 客户端展示

- **WHEN** 用户打开群组信息
- **THEN** 成员行显示群主/管理员徽标，并按当前角色显示可用操作

### Requirement: 群组权限位

群主 SHALL 能配置管理员与普通成员的管理能力；权限位 MUST 在服务端强制生效。

#### Scenario: 禁止管理员改资料

- **WHEN** 群主关闭“管理员可修改群名与公告”
- **THEN** 管理员改名/编辑公告返回 404

#### Scenario: 禁止管理员管理成员

- **WHEN** 关闭“管理员可管理成员”
- **THEN** 管理员移除普通成员返回 404

#### Scenario: 禁止成员拉人

- **WHEN** 关闭“普通成员可添加成员”
- **THEN** 普通成员添加成员返回 404，管理员仍可添加

#### Scenario: 群主不受限

- **WHEN** 任一权限位关闭
- **THEN** 群主仍可执行对应操作

#### Scenario: 客户端开关

- **WHEN** 群主打开群组信息
- **THEN** 可切换三个权限位并看到实时结果

### Requirement: 群组自定义角色标签

群主 SHALL 能创建和删除群组自定义角色标签，并分配给成员。

#### Scenario: 创建角色

- **WHEN** 群主输入名称并创建
- **THEN** 角色出现在群组摘要与群组信息中

#### Scenario: 分配标签

- **WHEN** 群主点击成员标签按钮
- **THEN** 标签按角色顺序循环，最后回到无标签

#### Scenario: 删除角色

- **WHEN** 群主删除角色
- **THEN** 所有成员引用被清空，列表移除

#### Scenario: 数量限制

- **WHEN** 已创建 10 个角色后再创建
- **THEN** 返回 400

#### Scenario: 越权

- **WHEN** 非群主创建/删除/分配
- **THEN** 返回 404

#### Scenario: 权限不变

- **WHEN** 成员获得自定义标签
- **THEN** 其群主/管理员/成员权限不改变

### Requirement: 群组自定义角色权限位

群主 SHALL 能为自定义角色开启管理成员与修改资料权限；服务端 MUST 合并内置管理员与自定义角色权限执行校验。

#### Scenario: 自定义角色改资料

- **WHEN** 角色开启 `can_edit_info` 且成员持有该角色
- **THEN** 成员可改名与编辑公告

#### Scenario: 自定义角色管理成员

- **WHEN** 角色开启 `can_manage_members`
- **THEN** 成员可移除普通成员并添加成员

#### Scenario: 关闭权限

- **WHEN** 群主关闭对应权限位
- **THEN** 持角色成员的相关操作返回 404

#### Scenario: 内置管理员

- **WHEN** 成员是内置管理员
- **THEN** 仍按群组管理员权限开关判断

#### Scenario: 群主

- **WHEN** 群主操作
- **THEN** 始终不受自定义角色权限限制

### Requirement: 群组成员搜索

客户端 SHALL 在群组信息面板的成员列表提供按成员名称搜索的过滤入口。

#### Scenario: 过滤群成员

- **WHEN** 用户在群成员搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的群成员，角色设置与移除仍作用于对应成员

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的群成员
- **THEN** 显示「没有匹配的成员。」；清空关键字后恢复显示全部群成员

### Requirement: 群组添加成员搜索

客户端 SHALL 在群组信息面板的添加成员候选列表提供关键词搜索。

#### Scenario: 过滤候选好友

- **WHEN** 用户在添加成员搜索框输入关键字
- **THEN** 只显示名称或活动状态包含该关键字（不区分大小写、忽略首尾空白）且尚未在群内的好友，点击添加仍作用于对应好友

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的候选好友
- **THEN** 显示「没有匹配的好友」；清空关键字后恢复显示全部候选好友

### Requirement: 群组自定义角色搜索

客户端 SHALL 在群组信息面板的自定义角色列表提供按角色名称搜索的过滤入口。

#### Scenario: 过滤群组角色

- **WHEN** 群主在群组角色搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的自定义角色，权限切换与删除仍作用于对应角色

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的自定义角色
- **THEN** 显示「没有匹配的角色。」；清空关键字后恢复显示全部自定义角色

### Requirement: 群组通话参与者搜索

客户端 SHALL 在群组通话面板的参与者管理列表提供按参与者名称搜索的过滤入口。

#### Scenario: 过滤参与者

- **WHEN** 用户在参与者搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的参与者，静音与移出仍作用于对应参与者

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的参与者
- **THEN** 显示「没有匹配的参与者。」；清空关键字后恢复显示全部参与者
