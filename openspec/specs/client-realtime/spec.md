# client-realtime Specification

## Purpose

定义客户端实时通道与消息写路径：WebSocket 生命周期、断线补偿、事件应用，以及发送/编辑/删除/回应/已读/输入中的端到端一致性。

## Requirements

### Requirement: Gateway 连接与订阅

客户端 SHALL 使用 access token 连接 `/ws/gateway`，收到 `READY` 后进入在线状态，并只订阅当前账号可见的 server/dm。连接 MUST 每 30 秒发送 `PING`，连续两次无 `PONG` 或连接断开时进入重连。

#### Scenario: 建立连接

- **WHEN** 登录同步完成
- **THEN** 客户端连接 Gateway 并收到 `READY`，顶部显示在线状态

#### Scenario: 心跳丢失

- **WHEN** 连续 60 秒没有收到任何下行消息且 `PING` 无响应
- **THEN** 客户端关闭连接、显示「重连中」并按退避重试

#### Scenario: 鉴权失败

- **WHEN** Gateway 以 4001 关闭
- **THEN** 客户端刷新 token 后重连；刷新失败则退出登录

### Requirement: 断线补偿与事件顺序

重连时客户端 SHALL 携带最后收到的 event id 作为 `?since`。收到的事件 MUST 按 id 去重、按到达顺序应用；服务端返回 `READY` 时 MUST 用它重建状态而不是追加。

#### Scenario: 补发遗漏

- **WHEN** 断线期间产生了 3 条消息，重连带最后 event id
- **THEN** 3 条消息按原顺序出现，无重复、无丢失

#### Scenario: 游标过期

- **WHEN** 重连收到 `READY` 而非补发
- **THEN** 客户端清空当前会话缓存并按 `READY`/重新拉取结果重建

#### Scenario: 重复事件

- **WHEN** 同一 event id 因重连被投递两次
- **THEN** 第二次被忽略，消息与角标不重复增加

### Requirement: 消息发送与乐观更新

发送消息时客户端 SHALL 立即插入「发送中」消息并生成 `client_nonce`，成功后用服务端 id 替换临时项，失败则标记失败并允许重试。重试 MUST 复用同一 nonce。

#### Scenario: 发送成功

- **WHEN** 用户在频道发送文本
- **THEN** 消息立即出现为「发送中」，收到响应或 `MESSAGE_CREATE` 后变为已发送并带服务端 id

#### Scenario: 发送失败

- **WHEN** 请求返回 4xx/5xx 或超时
- **THEN** 消息显示失败状态与重试按钮，正文保留

#### Scenario: 重试幂等

- **WHEN** 用户点击失败消息的重试
- **THEN** 使用原 nonce 重发，服务端只保留一条

### Requirement: 消息编辑、删除与回应

客户端 SHALL 将编辑/删除/回应/置顶/已读操作发送到对应端点，并在成功响应或实时事件到达时更新 UI。编辑 MUST 展示编辑历史；删除 MUST 显示墓碑或移除，取决于当前视图。

#### Scenario: 编辑

- **WHEN** 作者编辑自己的消息成功
- **THEN** 正文更新并显示「已编辑」，编辑历史可查看旧版本

#### Scenario: 他人删除

- **WHEN** 收到 `MESSAGE_DELETE`
- **THEN** 消息从列表移除/变墓碑，引用它的回复显示原消息已删除

#### Scenario: 回应

- **WHEN** 用户点击表情回应
- **THEN** 计数与「我的回应」状态立即更新，失败时回滚

### Requirement: 已读与输入中

客户端 SHALL 在打开/聚焦会话时上报已读位置，并在输入时发送 `TYPING`（HTTP 或 Gateway）。收到的 `TYPING_START` MUST 在数秒后自动消失。

#### Scenario: 已读上报

- **WHEN** 用户打开有未读的频道
- **THEN** 客户端上报最后一条可见消息 id，角标清零

#### Scenario: 输入提示

- **WHEN** 另一位成员正在输入
- **THEN** 输入区上方显示「X 正在输入」，4 秒无新事件后消失

### Requirement: 实时事件 reducer 的覆盖

客户端 SHALL 处理文档第 4.1 节的 30 类事件：消息、回应、输入、频道/分类、服务器、成员、角色、权限、邀请、审核、在线状态、好友、分组、私信、消息请求、话题、投票、论坛、日程、加成、欢迎、通知、语音、呼叫、书签。未知事件 MUST 忽略且不断开连接。

#### Scenario: 成员加入

- **WHEN** 收到 `MEMBER_JOIN`
- **THEN** 成员栏出现该用户，服务器成员数加一

#### Scenario: 权限变更

- **WHEN** 收到 `PERMISSIONS_UPDATE`
- **THEN** 客户端重新拉取当前服务器频道树与权限，隐藏无权频道

#### Scenario: 未知事件

- **WHEN** 服务端新增客户端未识别的事件
- **THEN** 客户端忽略该事件，连接与现有状态不受影响

### Requirement: 真实消息转发

客户端 SHALL 在登录状态下通过服务端转发消息到频道或私信，并展示来源；离线模式 MAY 保留本地演示行为。

#### Scenario: 频道转发到频道

- **WHEN** 用户把频道消息转发到另一个频道
- **THEN** 目标频道收到 `type=forward` 的消息，正文上方显示「转发自 #原频道」

#### Scenario: 频道转发到私信

- **WHEN** 用户把频道消息转发到好友私信
- **THEN** 双方收到该私信消息，`payload.forward_from.is_dm=false`，来源标签可点击跳回频道

#### Scenario: 私信转发到频道

- **WHEN** 用户在私信中转发一条消息到频道
- **THEN** 频道消息来源显示「转发自 @好友」，点击可打开对应私信

#### Scenario: 离线

- **WHEN** 后端不可达
- **THEN** 保留本地插入的转发消息并提示已转发到目标

#### Scenario: 权限

- **WHEN** 用户对目标频道没有 SEND_MESSAGES 或不是私信参与者
- **THEN** 分别返回 403/404，不产生消息

### Requirement: 频道已读回执

客户端 SHALL 使用 `/channels/{id}/read-states` 为本人消息展示真实读者。

#### Scenario: 有人读到

- **WHEN** 成员 B 的最后已读位置晚于或等于本人某条消息
- **THEN** 该消息显示「已读 1 人」，点开显示 B 的名字与时间

#### Scenario: 无人读到

- **WHEN** 没有任何成员读到该消息
- **THEN** 状态保持「已送达」，不显示已读详情

#### Scenario: 刷新

- **WHEN** 用户打开频道或消息加载完成
- **THEN** 客户端重新拉取已读位置并更新自己的消息

### Requirement: 频道回执实时刷新

频道已读位置变化时，系统 SHALL 向同服务器成员广播 `READ_RECEIPT`，客户端 SHALL 在当前频道收到他人事件时刷新读者列表。

#### Scenario: 他人阅读当前频道

- **WHEN** 成员 B 在频道 A 标记已读
- **THEN** 正在查看 A 的其他成员收到 `READ_RECEIPT` 并刷新回执

#### Scenario: 非当前频道

- **WHEN** 客户端收到其它频道的 `READ_RECEIPT`
- **THEN** 不发起刷新请求

#### Scenario: 自己已读

- **WHEN** 事件 user_id 等于自己
- **THEN** 忽略，避免重复刷新

### Requirement: 长会话渲染与驻留上限

客户端 SHALL 渲染消息时避免复制整个列表，并 MUST 将频道常驻消息限制在固定上限内；
被裁剪的历史 MUST 能通过分页重新加载。

#### Scenario: 每帧零拷贝

- **WHEN** 聊天区渲染
- **THEN** 直接读取当前消息切片，不构造整份 `Vec<Message>` 副本

#### Scenario: 超过上限

- **WHEN** 频道消息超过 600 条且用户位于底部时收到新消息
- **THEN** 从最旧开始裁剪到 600 条，`has_more` 变为 true，视图保持贴底

#### Scenario: 重新加载历史

- **WHEN** 用户点击「加载更早」
- **THEN** 以当前最早消息 id 为游标拉取更早一页，裁剪掉的消息重新出现

#### Scenario: 向上翻阅

- **WHEN** 用户不在底部（正在看历史）
- **THEN** 不执行裁剪，避免视口跳动

### Requirement: 正文链接可点击

客户端 SHALL 在消息正文中识别 http(s) URL 并允许点击打开系统浏览器；识别边界 MUST 不把中文标点
或后续文本算进链接。

#### Scenario: 中文句子中的链接

- **WHEN** 消息为「看 https://example.com/a?b=1。然后」
- **THEN** 链接只包含 `https://example.com/a?b=1`，可点击打开

#### Scenario: 尾部标点

- **WHEN** 链接后紧跟英文句号/逗号
- **THEN** 标点不包含在 URL 内

#### Scenario: 非 http(s)

- **WHEN** 文本包含 `file://` 或普通单词
- **THEN** 按普通文本显示，不触发打开

#### Scenario: 与表情/提及共存

- **WHEN** 链接内部含 `:` 或 `@`
- **THEN** 整段 URL 优先消费，不拆成表情或提及

### Requirement: 消息列表虚拟滚动

客户端 SHALL 只为可见范围构建消息行；增删消息 MUST 通过列表增量操作保持滚动位置，
MUST NOT 因每帧全量构建导致长会话卡顿。

#### Scenario: 只构建可见行

- **WHEN** 频道有数百条消息
- **THEN** 仅可见窗口与过扫描范围内的行被构建和测量

#### Scenario: 新消息

- **WHEN** 用户位于底部时收到新消息
- **THEN** 列表追加一项并继续贴底，已有行不重建

#### Scenario: 加载更早

- **WHEN** 用户点击「加载更早」
- **THEN** 旧页插入列表头部，当前阅读位置不跳动

#### Scenario: 贴底裁剪

- **WHEN** 到达 600 条上限并裁剪最旧消息
- **THEN** 列表头部移除对应项并保持贴底

#### Scenario: 编辑/预览更新

- **WHEN** 消息被编辑或链接预览补全
- **THEN** 该行重新测量高度，其他行位置按列表自动调整

### Requirement: 定位与已读

打开会话、未读分隔线、搜索跳转 SHALL 在列表条数同步后定位；定位完成前 MUST NOT 自动标记已读。

#### Scenario: 打开有未读的频道

- **WHEN** 进入存在未读的会话
- **THEN** 列表同步条数后滚动到未读分隔线，未读保持

#### Scenario: 重启后历史按钮

- **WHEN** 频道最近一页之后仍有更早消息
- **THEN** 重启后显示「加载更早」，可继续分页

### Requirement: 编辑历史搜索

客户端 SHALL 在编辑历史浮层提供按旧版本正文搜索的过滤入口。

#### Scenario: 过滤编辑历史

- **WHEN** 用户在编辑历史搜索框输入关键字
- **THEN** 只显示正文包含该关键字（不区分大小写、忽略首尾空白）的旧版本，版本号保持原始序号并仍按最近版本在上展示

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的旧版本
- **THEN** 显示「没有匹配的版本。」；清空关键字后恢复显示全部编辑历史

### Requirement: 已读回执读者搜索

客户端 SHALL 在已读回执详情浮层提供按读者名称搜索的过滤入口。

#### Scenario: 过滤读者

- **WHEN** 用户在已读回执搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的读者，头部仍显示读者总数

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的读者
- **THEN** 显示「没有匹配的读者。」；清空关键字后恢复显示全部读者
