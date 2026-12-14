# realtime-gateway Specification

## Purpose

定义实时 Gateway 的对外契约：连接鉴权、订阅范围、30 类下行事件、心跳、上行命令白名单与断线补偿。它保证客户端不会收到越权事件，并能在短暂断网后补齐状态。

## Requirements

### Requirement: 连接鉴权与订阅范围

系统 SHALL 只允许持有效 access token 的用户建立 `/ws/gateway` 连接，并在连接时把订阅范围初始化为其加入的服务器与参与的 DM。所有下行事件 MUST 按订阅范围过滤，跨服务器或非参与 DM 的事件不得投递。

#### Scenario: 无效 token

- **WHEN** 客户端携带过期或伪造 token 连接
- **THEN** 服务端以 4001 关闭连接，不发送 `READY`

#### Scenario: 首次连接

- **WHEN** 合法用户连接成功
- **THEN** 收到 `READY`，包含用户摘要、服务器 id 列表、DM id 列表与 30 秒心跳间隔

#### Scenario: 修改订阅

- **WHEN** 客户端发送 `SUBSCRIBE` 只保留部分服务器
- **THEN** 后续事件只推送保留范围内的内容，未订阅服务器的消息不再到达

#### Scenario: 越权订阅

- **WHEN** 客户端 `SUBSCRIBE` 包含自己未加入的服务器 id
- **THEN** 服务端忽略该 id，连接仍保持可用

#### Scenario: DM 事件隔离

- **WHEN** 某个 DM 产生新消息
- **THEN** 只有该 DM 的两位参与者收到 `MESSAGE_CREATE`，其他订阅者收不到

### Requirement: 事件目录与信封格式

系统 SHALL 使用统一的 JSON 信封 `{event, id, ts, data}`，并覆盖文档第 4.1 节的 30 类事件。事件名 MUST 使用大写常量；未知事件 MUST 被客户端忽略而不影响连接。

#### Scenario: 信封字段

- **WHEN** 任意事件下行
- **THEN** `event` 为字符串、`id` 为可排序字符串、`ts` 为 ISO 8601 UTC、`data` 为对象

#### Scenario: 事件覆盖

- **WHEN** 依次触发消息、反应、频道、成员、角色、邀请、私信、通知、语音事件
- **THEN** 每个领域都产生文档中对应的事件名，无拼写偏差

#### Scenario: 未知事件

- **WHEN** 服务端推送客户端未实现的事件
- **THEN** 客户端忽略即可，连接不中断（服务端不依赖客户端确认）

### Requirement: 心跳与超时断开

系统 SHALL 支持 `PING/PONG` 心跳，期望间隔 30 秒。连续 2 个周期未收到任何客户端消息 MUST 断开连接；token 在连接期间过期 MUST 在下一个心跳周期关闭连接并返回 4001。

#### Scenario: 正常心跳

- **WHEN** 客户端每 30 秒发送 `PING`
- **THEN** 收到 `PONG`，连接保持

#### Scenario: 心跳丢失

- **WHEN** 客户端连续 60 秒无任何上行消息
- **THEN** 服务端关闭连接并清理订阅，不残留连接计数

#### Scenario: 连接期间 token 过期

- **WHEN** access token 到期后客户端继续发送 `PING`
- **THEN** 服务端以 4001 关闭连接，客户端应刷新 token 后重连

### Requirement: 断线补偿

系统 SHALL 支持 `?since=<event_id>` 重连，按事件 id 顺序补发该游标之后、且属于当前订阅范围的事件。补偿窗口 MUST 为 24 小时；游标早于窗口或不可解析时 MUST 退化为重新发送 `READY`。

#### Scenario: 补发遗漏事件

- **WHEN** 客户端携带最后收到的 event id 重连
- **THEN** 只收到该 id 之后的事件，顺序与产生顺序一致，不重复

#### Scenario: 游标过期

- **WHEN** `since` 早于 24 小时保留窗口
- **THEN** 服务端发送 `READY` 让客户端全量重建，不返回错误

#### Scenario: 越权补偿

- **WHEN** 补发范围内包含用户已退出服务器的历史事件
- **THEN** 这些事件被过滤，不投递

#### Scenario: 保留清理

- **WHEN** 事件超过 24 小时
- **THEN** 后台任务删除，补偿查询不再返回

### Requirement: 上行命令白名单

系统 SHALL 只接受 `SUBSCRIBE`、`TYPING`、`VOICE_STATE` 与 `PING` 四种上行命令。其他命令 MUST 返回 `ERROR` 事件且不断开连接；`TYPING` MUST 校验频道可见性与 `SEND_MESSAGES`。

#### Scenario: 非法命令

- **WHEN** 客户端发送 `MESSAGE_SEND`
- **THEN** 收到 `ERROR`，连接保持，消息不落库

#### Scenario: 非法 JSON

- **WHEN** 客户端发送无法解析的文本
- **THEN** 收到 `ERROR`，连接保持

#### Scenario: 无权输入状态

- **WHEN** 无 `SEND_MESSAGES` 的用户对某频道发送 `TYPING`
- **THEN** 不广播 `TYPING_START`，仅向发送者返回 `ERROR`

### Requirement: 事件与 REST 变更的一致性

系统 SHALL 保证每个成功的写操作产生与其语义匹配的实时事件，且 `client_nonce` 幂等重试只产生一次事件。事件 MUST 在数据库事务提交后发出，避免客户端看到未落库的数据。

#### Scenario: 发送消息

- **WHEN** `POST /channels/{id}/messages` 成功
- **THEN** 同一服务器订阅者各收到一次 `MESSAGE_CREATE`

#### Scenario: 幂等重试不重复广播

- **WHEN** 客户端用相同 `client_nonce` 重试发送
- **THEN** 返回首次结果，订阅者不收到第二条 `MESSAGE_CREATE`

#### Scenario: 事务失败

- **WHEN** 写操作在提交前失败
- **THEN** 不广播任何事件

### Requirement: 回显与乐观消息去重

客户端 SHALL 用服务端消息 id 或客户端 `client_nonce` 关联乐观消息、网关回显与 HTTP 响应；
同一消息在任意到达顺序下 MUST 只保留一条。

#### Scenario: 回显先到

- **WHEN** 发送后网关回显先于 HTTP 响应到达
- **THEN** 回显按 nonce 覆盖乐观消息，响应按 id/nonce 再覆盖同一位置，列表只有一条

#### Scenario: 响应先到

- **WHEN** HTTP 响应先到、回显后到
- **THEN** 回显按 id 覆盖，不新增第二条

#### Scenario: 私信

- **WHEN** 私信发送的乐观消息、回显与响应先后到达
- **THEN** 同样只保留一条，且 `client_nonce` 在序列化中可见

#### Scenario: 历史重复

- **WHEN** 本地快照已存在同 id 或同 nonce 的重复消息
- **THEN** 启动后自动去重，优先保留带服务端 id 的副本

### Requirement: 投票幂等

创建投票 SHALL 支持 `client_nonce`；相同 nonce 的重复请求 MUST 返回已有投票消息而不是新建。

#### Scenario: 重试创建投票

- **WHEN** 客户端用同一 nonce 重试创建投票
- **THEN** 返回同一 `id` 与 poll，频道内只有一条投票消息

#### Scenario: 乐观投票

- **WHEN** 投票响应到达
- **THEN** 按 nonce 替换本地乐观投票消息，不产生重复

### Requirement: Gateway 缺口恢复

服务端 SHALL 在无法按 `since` 补发事件时通过 READY 告知客户端存在缺口；客户端 MUST 重新拉取
结构与当前会话消息，不能静默接受缺失。

#### Scenario: 游标过期

- **WHEN** 客户端带超过保留窗口的 `since` 重连
- **THEN** READY 返回 `gap=true`、`replayed=false`

#### Scenario: 积压超限

- **WHEN** 待补发事件超过 500 条
- **THEN** 服务端不逐条重放，READY 返回 `gap=true`

#### Scenario: 客户端恢复

- **WHEN** 客户端收到 `gap=true` 的 READY
- **THEN** 刷新会话结构并重新拉取当前频道/私信最近 50 条，缺失消息出现

#### Scenario: 对账不误删

- **WHEN** 最近窗口覆盖本地部分消息
- **THEN** 窗口内以服务端为准，窗口外历史与发送中的乐观消息保留

### Requirement: 文件夹变更事件

网关 SHALL 在用户文件夹变更后推送 `SERVER_FOLDERS_UPDATE`。

#### Scenario: 新建

- **WHEN** 用户新建文件夹
- **THEN** 其在线设备收到 user scope 事件

#### Scenario: 修改

- **WHEN** 重命名、折叠或调整成员
- **THEN** 推送事件

#### Scenario: 排序

- **WHEN** 提交文件夹顺序
- **THEN** 推送事件

#### Scenario: 删除

- **WHEN** 删除文件夹
- **THEN** 推送事件

#### Scenario: 载荷

- **WHEN** 收到事件
- **THEN** 载荷为空对象，客户端自行拉取最新列表

### Requirement: 收藏频道同步

服务端 SHALL 在收藏变化后通知用户各端。

#### Scenario: 收藏

- **WHEN** 新增收藏
- **THEN** 推送 `CHANNEL_FAVORITES_UPDATE`

#### Scenario: 取消

- **WHEN** 删除收藏
- **THEN** 推送 `CHANNEL_FAVORITES_UPDATE`

#### Scenario: 幂等

- **WHEN** 重复收藏或取消不存在的收藏
- **THEN** 返回 204 且不重复推送

#### Scenario: 权限

- **WHEN** 收藏非成员服务器的频道或私信频道
- **THEN** 返回 404
