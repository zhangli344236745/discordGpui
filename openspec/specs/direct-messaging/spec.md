# direct-messaging Specification

## Purpose

定义一对一私信能力：DM 会话的规范化与复用、私信消息、陌生人的消息请求门控，以及私信语音/视频呼叫。它决定私信侧栏、聊天区和呼叫面板的数据来源。

## Requirements

### Requirement: DM 会话的规范化与复用

系统 SHALL 用有序用户对 `(user_a, user_b)`（`user_a < user_b`）唯一标识一个 DM 会话。任意一方重复发起会话 MUST 返回已存在的会话，而非创建新会话。已关闭的会话被重新发起时 MUST 重新打开。

#### Scenario: 双向发起复用同一会话

- **WHEN** A 向 B 发起 DM，随后 B 向 A 发起 DM
- **THEN** 两次返回同一个 `dm_id`，`dm_channels` 中只有一行

#### Scenario: 重新打开已关闭会话

- **WHEN** A 对 `closed=true` 的会话再次调用 `POST /dms`
- **THEN** 会话 `closed` 置为 false，历史消息保留

#### Scenario: 自我会话

- **WHEN** A 尝试与自己创建 DM
- **THEN** 系统返回 400 `VALIDATION_ERROR`

### Requirement: 私信消息的发送与分页

系统 SHALL 支持私信消息的游标分页、`client_nonce` 幂等、编辑留历史与软删。发送前 MUST 校验会话成员身份与屏蔽关系；非成员访问 MUST 返回 404。

#### Scenario: 幂等重试

- **WHEN** 客户端用同一个 `client_nonce` 重发私信
- **THEN** 系统返回首条消息，不新增记录，且只广播一次 `MESSAGE_CREATE`

#### Scenario: 非成员读取

- **WHEN** 用户 C 请求不属于自己的 DM 历史
- **THEN** 系统返回 404 `NOT_FOUND`

#### Scenario: 分页

- **WHEN** 客户端携带 `before=<message_id>&limit=50` 拉取历史
- **THEN** 返回按时间倒序的 `items` 与 `has_more`，不含已软删消息正文

### Requirement: 陌生人消息请求门控

当双方既非好友也无共同服务器时，首条私信 SHALL 进入消息请求而不是直接建立 DM。接收者接受后 MUST 创建或复用 DM 并投递首条消息；忽略或删除 MUST 不创建 DM。

#### Scenario: 陌生人首条消息

- **WHEN** 非好友 A 首次向 B 发送私信
- **THEN** 系统创建 `pending` 消息请求并保存 `first_message`，返回请求 id 而非消息 id

#### Scenario: 接受请求

- **WHEN** B 接受 A 的消息请求
- **THEN** 系统创建/复用 DM，把首条消息写入私信历史，二者收到 `DM_CREATE`

#### Scenario: 好友直接私信

- **WHEN** 已是好友的 A 向 B 发送私信
- **THEN** 直接写入 DM，不产生消息请求

#### Scenario: 请求列表筛选

- **WHEN** B 请求 `GET /message-requests?state=pending`
- **THEN** 只返回 pending 项并附带总数，已忽略/已删除项不出现

### Requirement: 私信已读与会话状态

系统 SHALL 支持按会话记录最后已读位置、置顶与关闭状态。标记已读 MUST 只前进不后退，并让该会话未读数归零。

#### Scenario: 标记已读

- **WHEN** B 打开会话并调用 `PATCH /dms/{id}/read`
- **THEN** 该会话未读数变为 0，其他会话不受影响

#### Scenario: 非参与者修改

- **WHEN** 非会话成员尝试置顶或关闭会话
- **THEN** 系统返回 404 `NOT_FOUND`

### Requirement: 私信呼叫状态机

系统 SHALL 为私信语音/视频呼叫维护 `ringing → active → ended` 状态，并只向通话双方广播 `CALL_RING/ACCEPT/DECLINE/END`。发起与接听 MUST 返回可加入 `dm:{call_id}` 房间的 LiveKit token。

#### Scenario: 发起呼叫

- **WHEN** A 在 DM 中发起 voice 呼叫
- **THEN** 创建 `ringing` 会话并返回 `{token, url, room}`，B 收到 `CALL_RING`

#### Scenario: 接听

- **WHEN** B 接受处于 `ringing` 的呼叫
- **THEN** 会话变为 `active`，B 获得订阅 token，A 收到 `CALL_ACCEPT`

#### Scenario: 拒接与挂断

- **WHEN** B 拒接，或任一方在 active 状态挂断
- **THEN** 会话变为 `ended` 并写入 `ended_at`，另一方收到 `CALL_DECLINE` 或 `CALL_END`

#### Scenario: 非法状态迁移

- **WHEN** 对已 `ended` 的呼叫再次接听或挂断
- **THEN** 挂断幂等返回当前状态，接听返回 409 `CONFLICT`

#### Scenario: 第三方操作

- **WHEN** 非通话参与者尝试接听、拒接或挂断
- **THEN** 系统返回 404 `NOT_FOUND`

### Requirement: 私信消息转发

私信会话 SHALL 支持把频道或私信消息转发进来，并把私信消息转发出去；转发来源必须可追溯并遵守屏蔽关系。

#### Scenario: 转发到私信

- **WHEN** 用户选择某条私信作为转发目标
- **THEN** 消息写入该 DM，双方收到 `MESSAGE_CREATE`，发送者已读位置前进

#### Scenario: 从私信转发

- **WHEN** 用户转发一条 DM 消息到频道
- **THEN** 目标消息的 `forward_from` 标记 `is_dm=true` 与好友名，客户端显示「转发自 @好友」

#### Scenario: 屏蔽

- **WHEN** 目标私信对端已屏蔽发送者
- **THEN** 返回 403 `DIRECT_MESSAGE`，不写入消息

#### Scenario: 非参与者

- **WHEN** 调用者不是来源 DM 或目标 DM 的参与者
- **THEN** 返回 404，不泄露会话内容

### Requirement: 私信已读回执

私信会话 SHALL 返回双方最后已读消息与展示信息，供客户端为本人消息显示真实读者。

#### Scenario: 对方已读

- **WHEN** 对方最后已读位置晚于或等于本人某条私信
- **THEN** 该消息显示「已读 1 人」，点开显示对方名字与时间

#### Scenario: 未读

- **WHEN** 对方最后已读位置早于本人最新消息
- **THEN** 最新消息保持「已送达」

#### Scenario: 刷新

- **WHEN** 用户打开或重新进入私信会话
- **THEN** 客户端拉取 read-states 并更新消息回执

#### Scenario: 非参与者

- **WHEN** 调用者不是该私信成员
- **THEN** 返回 404，不返回任何已读信息

### Requirement: 私信回执实时刷新

私信一方已读位置变化时，系统 SHALL 向双方广播 `DM_READ_RECEIPT`，客户端 SHALL 在当前私信收到对方事件时刷新读者列表。

#### Scenario: 对方阅读私信

- **WHEN** 对方在当前私信标记已读
- **THEN** 客户端收到 `DM_READ_RECEIPT` 并更新自己的消息回执

#### Scenario: 其它私信

- **WHEN** 收到非当前私信的已读事件
- **THEN** 不刷新当前会话

#### Scenario: 自己事件

- **WHEN** 事件 user_id 是自己
- **THEN** 忽略

### Requirement: 私信附件

系统 SHALL 允许私信消息携带附件，正文可以为空；附件 MUST 属于发送者且只能绑定一次。
私信消息序列化 MUST 返回附件列表，形状与频道消息一致。

#### Scenario: 仅附件私信

- **WHEN** 用户向私信发送 `attachment_ids=[file_id]` 且正文为空
- **THEN** 返回 201，`type=attachment`，`attachments` 含该文件

#### Scenario: 附件列表

- **WHEN** 拉取私信消息列表
- **THEN** 每条消息带 `attachments`，图片含 `thumbnail_url`

#### Scenario: 非法附件

- **WHEN** 附件属于其他用户或已绑定到别的消息
- **THEN** 消息仍创建但不包含该附件，不泄露他人文件

### Requirement: 转发到私信保留附件

把频道或私信消息转发到私信时，系统 SHALL 复制来源附件到新的存储 key 并绑定到转发消息，
同时保留来源 payload 中的贴纸 / GIF。

#### Scenario: 频道附件转发到私信

- **WHEN** 转发含 1 个附件的频道消息到私信
- **THEN** 私信返回 `attachments` 含 1 项且 id 与原附件不同，`payload.forward_attachment_count=1`

#### Scenario: 私信来源转发

- **WHEN** 转发一条带附件的私信消息到频道
- **THEN** 新频道消息包含复制后的附件

#### Scenario: 原附件删除

- **WHEN** 来源附件之后被清理
- **THEN** 转发副本仍可访问

### Requirement: 私信贴纸与 GIF

系统 SHALL 允许私信消息引用目录中的贴纸或 GIF，校验后写入 payload；未知 id MUST 返回 404，
附件与贴纸/GIF MUST 互斥。

#### Scenario: 发送贴纸

- **WHEN** 用户向私信发送 `sticker_id=laugh`
- **THEN** 返回 `type=sticker`，`payload.sticker.url` 指向该贴纸

#### Scenario: 发送 GIF

- **WHEN** 用户向私信发送 `gif_id=party`
- **THEN** 返回 `type=gif`，`payload.gif.title` 为「庆祝」

#### Scenario: 未知 id

- **WHEN** 贴纸 id 不在目录中
- **THEN** 返回 404，不创建消息

#### Scenario: 内容互斥

- **WHEN** 同时提交附件与贴纸
- **THEN** 返回 400 `VALIDATION_ERROR`

### Requirement: 未知会话消息缓冲

私信消息先于 `DM_CREATE` 到达时，客户端 SHALL 缓冲该消息并在会话结构刷新后补入，
MUST NOT 静默丢弃。

#### Scenario: 新会话首条消息

- **WHEN** 收到某 `dm_id` 的消息但本地尚无该会话映射
- **THEN** 消息进入缓冲；结构刷新后出现在对应私信列表并计入未读

#### Scenario: 缓冲上限

- **WHEN** 未知会话消息超过 50 条仍未建立映射
- **THEN** 后续消息丢弃，已缓冲的不重复

### Requirement: 私信历史分页

客户端 SHALL 支持私信向更早历史分页；服务端 MUST 按 `before` 返回上一页并给出 `has_more`。

#### Scenario: 继续加载

- **WHEN** 私信存在更早消息且用户点击「加载更早」
- **THEN** 以当前最早消息 id 拉取上一页，按时间顺序前插并去重

#### Scenario: 取完

- **WHEN** 服务端返回 `has_more=false`
- **THEN** 不再显示加载按钮，也不重复请求

#### Scenario: 打开会话

- **WHEN** 首次打开私信
- **THEN** 最近 50 条加载完成，同时记录是否还有更早历史

### Requirement: 私信驻留上限

私信 SHALL 与频道一致限制常驻消息数量；裁剪 MUST 只发生在贴底时，且历史可重新加载。

#### Scenario: 贴底裁剪

- **WHEN** 私信消息超过 600 条且用户位于底部时收到新消息
- **THEN** 裁剪最旧消息，`dm_has_more=true`，视图贴底

#### Scenario: 向上翻阅

- **WHEN** 用户正在查看较早私信
- **THEN** 不裁剪，避免视口跳动

### Requirement: 私信正在输入

私信 SHALL 在对方输入时显示「正在输入」；只有会话双方能收到该事件，自己的输入不显示。

#### Scenario: 对方输入

- **WHEN** A 在私信中输入文字
- **THEN** B 当前打开该私信时显示「A 正在输入…」

#### Scenario: 非当前会话

- **WHEN** 收到其他私信的 typing 事件
- **THEN** 不改变当前会话的提示

#### Scenario: 非成员

- **WHEN** 非会话成员调用 typing 接口
- **THEN** 返回 404，不广播

#### Scenario: 自己

- **WHEN** 客户端收到自己触发的 typing
- **THEN** 忽略，不显示提示

### Requirement: 私信会话列表批量汇总

私信列表接口 MUST 批量加载伙伴、最后消息、草稿与未读，查询次数不得随会话数线性增长。

#### Scenario: 拉取私信列表

- **WHEN** 用户请求私信会话列表
- **THEN** 服务端以常数级查询返回每个会话的伙伴、预览、未读与置顶状态

#### Scenario: 未读准确性

- **WHEN** 不同会话有不同已读游标与新消息
- **THEN** 每个会话未读数与单会话摘要一致

#### Scenario: 草稿标记

- **WHEN** 某会话存在草稿
- **THEN** 列表项 `has_draft` 为 true

#### Scenario: 查询回归

- **WHEN** 测试拉取 6 个会话
- **THEN** SELECT 语句数量保持在阈值内

### Requirement: 消息请求搜索

客户端 SHALL 在消息请求面板提供按发送者或消息预览搜索请求的过滤入口。

#### Scenario: 按发送者或预览过滤

- **WHEN** 用户在消息请求面板的搜索框输入关键字
- **THEN** 只显示当前状态筛选下发送者或消息预览包含该关键字（不区分大小写、忽略首尾空白）的请求，并同步各状态 chip 的计数

#### Scenario: 无匹配与清空

- **WHEN** 关键字没有匹配请求
- **THEN** 显示「没有匹配的请求」；清空关键字后恢复显示当前状态筛选下的全部请求
