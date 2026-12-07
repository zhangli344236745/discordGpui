# search-and-notifications Specification

## Purpose

定义跨会话的检索与提醒能力：消息全文搜索、频道内过滤、搜索补全、用户级视图状态与草稿、通知收件箱与未读角标、推送端点注册。它让客户端首屏、侧栏和搜索页可以完全由服务端驱动。

## Requirements

### Requirement: 全局消息搜索

系统 SHALL 提供跨频道与私信的全文搜索，支持 `q`、`scope=server|all|dm|everywhere`、`from:`、`has:`、`after:`、`before:` 过滤，并按游标分页返回命中片段。结果 MUST 只包含调用者有权查看的会话，无权内容不得以任何形式泄露。

#### Scenario: 服务器内搜索

- **WHEN** 用户在服务器 A 内搜索 `q=部署 scope=server`
- **THEN** 只返回 A 内可见频道的命中，包含消息 id、频道 id、作者、时间与高亮片段

#### Scenario: 无权频道过滤

- **WHEN** 某频道 deny 了调用者的 `VIEW_CHANNEL`
- **THEN** 即使正文命中，该频道消息也不出现在结果中

#### Scenario: 操作符组合

- **WHEN** 使用 `from:alice has:link after:2026-11-01`
- **THEN** 只返回 alice 发送、含链接且时间晚于指定日期的消息

#### Scenario: 游标分页

- **WHEN** 结果超过一页并携带上一页返回的游标
- **THEN** 返回下一批结果且不重复、不跳项，`has_more` 准确

#### Scenario: 中文检索

- **WHEN** 搜索中文关键词
- **THEN** 通过 trigram 索引命中包含该连续子串的消息

### Requirement: 会话内搜索

系统 SHALL 提供单频道或单会话的搜索，语义与全局搜索一致但范围固定，且 MUST 校验 `VIEW_CHANNEL`/DM 成员身份。

#### Scenario: 频道内搜索

- **WHEN** 成员在可见频道内搜索关键词
- **THEN** 只返回该频道命中，按时间倒序，支持游标

#### Scenario: 私信内搜索

- **WHEN** 会话参与者在 DM 内搜索
- **THEN** 只返回该 DM 的消息，非参与者得到 404

### Requirement: 搜索补全

系统 SHALL 为快速切换器提供补全建议，覆盖可见频道名、用户名与支持的命令，结果 MUST 按匹配度排序并限制条数。

#### Scenario: 前缀匹配

- **WHEN** 输入 `de` 触发补全
- **THEN** 返回名称以 `de` 开头的可见频道与用户，最多 20 条，不含无权频道

#### Scenario: 空查询

- **WHEN** `q` 为空或只有空白
- **THEN** 返回 400 `VALIDATION_ERROR`

### Requirement: 用户级频道视图状态

系统 SHALL 按用户保存频道折叠、通知覆盖与最后已读位置，并支持整体读取与单项更新。写入 MUST 只影响调用者自己的状态，且 `last_read_message_id` 只能前进。

#### Scenario: 折叠频道

- **WHEN** 用户把某频道 `collapsed` 设为 true
- **THEN** 仅该用户的状态更新，其他成员侧栏不受影响

#### Scenario: 已读位置后退

- **WHEN** 用户提交比当前更早的 `last_read_message_id`
- **THEN** 系统保留较新的位置，不产生未读回升

#### Scenario: 读取全部状态

- **WHEN** 客户端请求 `GET /me/channel-state`
- **THEN** 返回该用户所有频道的折叠、通知级别与已读位置

### Requirement: 跨设备草稿

系统 SHALL 按 `(user_id, scope)` 保存草稿正文与待发附件，支持覆盖写入与清空。空正文且无附件 MUST 删除草稿记录，使侧栏草稿标记消失。

#### Scenario: 保存草稿

- **WHEN** 用户在频道输入框失焦时提交非空正文
- **THEN** 草稿被写入，重新进入该会话时返回相同正文

#### Scenario: 清空草稿

- **WHEN** 用户提交空正文且无附件，或消息发送成功
- **THEN** 该 scope 的草稿记录被删除

#### Scenario: 隔离

- **WHEN** A 保存草稿后 B 读取自己的草稿
- **THEN** B 看不到 A 的内容

### Requirement: 通知收件箱与未读计数

系统 SHALL 聚合 mention、未读、私信与好友请求四类通知，支持按类型筛选、分页与批量已读。未读计数 MUST 按服务器与频道分组返回，且与已读操作即时一致。

#### Scenario: 收件箱列表

- **WHEN** 用户请求 `GET /notifications?kind=mention`
- **THEN** 只返回 mention 通知，按时间倒序，含目标频道与会话信息

#### Scenario: 批量已读

- **WHEN** 用户提交若干通知 id 或 `all=true`
- **THEN** 对应通知 `read=true`，未读计数同步减少

#### Scenario: 未读角标

- **WHEN** 用户请求 `GET /notifications/unread-counts`
- **THEN** 返回每个服务器的未读总数与每个频道的未读数，不含已读项

#### Scenario: 越权已读

- **WHEN** 用户提交不属于自己的通知 id
- **THEN** 系统忽略这些 id，不修改他人通知

### Requirement: 推送端点注册

系统 SHALL 接受 WebPush/APNs 端点注册，按用户保存端点与密钥，重复注册 MUST 幂等。Demo 阶段只持久化端点，不实际投递推送。

#### Scenario: 注册端点

- **WHEN** 已登录用户提交有效 endpoint 与 keys
- **THEN** 端点被保存，重复提交同一 endpoint 不产生重复项

#### Scenario: 非法端点

- **WHEN** endpoint 不是 http(s) URL 或缺少必要密钥
- **THEN** 系统返回 400 `VALIDATION_ERROR`

### Requirement: 客户端通知中心分诊

客户端 SHALL 按服务端通知的真实来源展示收件箱，支持按来源筛选、按来源分组、跳转到对应会话，并把已读状态同步到服务端；无法解析的目标 MUST 安全回退，不得崩溃或误导跳转。

#### Scenario: 按来源筛选

- **WHEN** 用户选择「未读」「提及」「私信」「频道」「好友请求」或「系统」
- **THEN** 只显示对应来源或未读条目，每个标签显示条数，「全部」按来源分组展示

#### Scenario: 已读同步

- **WHEN** 用户点击某条服务端通知或「全部已读」
- **THEN** 客户端调用 `POST /notifications/read`（`ids[]` 或 `all=true`）并本地标记已读，其他设备重新同步后同样为已读

#### Scenario: 清除已读

- **WHEN** 用户点击「清除已读 N」
- **THEN** 已读条目从当前收件箱移除，未读条目与服务端记录不受影响

#### Scenario: 目标解析

- **WHEN** 收到 `target_kind=channel` 或 `target_kind=dm` 的通知
- **THEN** 分别解析到本地服务器/频道或私信会话并跳转；解析失败时回退到好友页并保留通知内容

### Requirement: 未读分隔线定位

客户端 SHALL 在打开有未读的会话时把「上次读到的位置」呈现为未读分隔线，并在用户真正读到底部时才标记已读；分隔线位置 MUST 在加载更早消息后保持稳定。

#### Scenario: 打开有未读的频道

- **WHEN** 用户切换到一个存在未读消息的频道或私信
- **THEN** 消息列表定位到未读分隔线，未读角标保留，直到用户滚动到底或点击「跳到最新」

#### Scenario: 一键定位

- **WHEN** 用户点击右下角「N 条未读 · 定位」
- **THEN** 列表滚到第一条未读消息，分隔线可见，不改变已读状态

#### Scenario: 加载更早消息

- **WHEN** 用户在保持未读的情况下加载更早的消息页
- **THEN** 分隔线仍位于最后已读消息之后，不随总条数变化而漂移

#### Scenario: 读到最新

- **WHEN** 用户滚动到底部或点击分隔线的「跳到最新」
- **THEN** 未读清零，最后已读消息 id 更新并同步到服务端，其他设备同步清除角标

### Requirement: 客户端通知增量分页

客户端 SHALL 在收件箱按游标继续加载更早的服务端通知，并在没有更多数据时隐藏加载入口；增量结果 MUST 去重且保持时间倒序。

#### Scenario: 加载更早通知

- **WHEN** 用户点击收件箱底部的「加载更早的通知」
- **THEN** 客户端以当前最后一条通知 id 作为 `before` 请求下一页，并把结果追加到列表末尾

#### Scenario: 没有更多

- **WHEN** 服务端返回 `has_more=false`
- **THEN** 「加载更早的通知」按钮消失，不再发起请求

#### Scenario: 去重

- **WHEN** 加载期间列表已被实时事件刷新，返回页包含已有通知
- **THEN** 重复 id 不重复展示，顺序仍为新到旧

#### Scenario: 加载中

- **WHEN** 上一页请求尚未完成
- **THEN** 按钮显示「加载中…」且不重复发起请求

### Requirement: 会话内提及导航

客户端 SHALL 统计当前会话中提及本人、`@everyone` 或 `@here` 的消息，并允许用户按顺序跳转到上一条 / 下一条提及。

#### Scenario: 显示提及数

- **WHEN** 当前频道/私信存在 `@我`、`@everyone` 或 `@here` 的消息
- **THEN** 标题栏显示「@N」入口，N 为当前已加载消息中的提及条数

#### Scenario: 循环下一条

- **WHEN** 用户按 Alt+↓ 或点击「@N」
- **THEN** 滚动到当前消息之后的下一条提及并高亮；到头后回到第一条

#### Scenario: 上一条

- **WHEN** 用户按 Alt+↑
- **THEN** 滚动到当前提及之前的上一条；未开始定位时跳到最后一条

#### Scenario: 避免误命中

- **WHEN** 正文包含 `@demolition` 而用户名是 `demo`
- **THEN** 该消息不计入提及；`@demo你好` 仍算命中

### Requirement: 客户端收件箱按服务器筛选

当通知来自多个服务器时，客户端 SHALL 提供按服务器筛选的入口，并让计数、列表与已读操作都作用于当前筛选范围。

#### Scenario: 选择服务器

- **WHEN** 用户在收件箱点击「通话测试 6」
- **THEN** 列表只显示该服务器的频道通知，头部未读数与来源 chip 计数同步收窄

#### Scenario: 全部服务器

- **WHEN** 用户点击「全部服务器」
- **THEN** 私信、好友请求与所有服务器的频道通知重新出现

#### Scenario: 已读只影响当前服务器

- **WHEN** 在某服务器筛选下点击「全部已读」
- **THEN** 只把该服务器的未读通知标记已读（服务端按 ids 更新），其它服务器未读保持

#### Scenario: 清除已读

- **WHEN** 在某服务器筛选下点击「清除已读 N」
- **THEN** 只从收件箱移除该服务器的已读条目，其它服务器不受影响

#### Scenario: 重新打开

- **WHEN** 用户关闭后再次打开收件箱
- **THEN** 筛选恢复为「全部服务器」，避免服务器顺序变化导致误选

### Requirement: 客户端收件箱按日期分组

客户端 SHALL 按通知创建日期分组展示收件箱，至少区分「今天」「昨天」与更早日期，并在组头显示条数。

#### Scenario: 今天与昨天

- **WHEN** 收件箱同时有今天和昨天的通知
- **THEN** 列表先显示「今天 N」，再显示「昨天 N」，组内按时间倒序

#### Scenario: 更早日期

- **WHEN** 通知来自更早的日期
- **THEN** 组头显示「M月D日」；跨年时显示「YYYY年M月D日」

#### Scenario: 筛选后分组

- **WHEN** 用户先按服务器或来源筛选
- **THEN** 日期分组与组头条数只统计当前筛选范围内的通知

#### Scenario: 无时间字段

- **WHEN** 通知是本地聚合生成、没有创建时间
- **THEN** 归入「最近」分组，不丢失也不显示错误日期

### Requirement: 通知单条已读与未读切换

系统 SHALL 允许用户把单条通知在已读与未读之间切换，并把状态同步到其它设备；未读操作 MUST 只影响调用者自己的通知。

#### Scenario: 标为未读

- **WHEN** 用户点击某条已读通知右侧的「标为未读」
- **THEN** 该通知恢复未读圆点与角标，客户端调用 `POST /notifications/unread` 并刷新服务端状态

#### Scenario: 恢复已读

- **WHEN** 用户点击未读通知（或以后提供单条已读按钮）
- **THEN** 调用 `POST /notifications/read`，该通知从未读计数中移除

#### Scenario: 多端同步

- **WHEN** 一台设备把通知标为未读
- **THEN** 同一账号的其它在线设备收到 `NOTIFICATION_UPDATE` 后刷新收件箱，未读角标一致

#### Scenario: 越权

- **WHEN** 用户提交不属于自己的通知 id
- **THEN** 系统忽略这些 id，不修改他人通知

#### Scenario: 不误跳转

- **WHEN** 用户点击「标为未读」
- **THEN** 只切换已读状态，不进入通知对应的频道或私信

### Requirement: 客户端收件箱搜索

客户端 SHALL 允许用户按关键词过滤收件箱通知，匹配标题或正文且不区分大小写，并与服务器/来源筛选和日期分组叠加。

#### Scenario: 搜索标题或正文

- **WHEN** 用户在收件箱搜索「部署」
- **THEN** 只显示标题或正文包含「部署」的通知，头部与来源 chip 计数同步收窄

#### Scenario: 不区分大小写

- **WHEN** 搜索「deploybot」而标题是「DeployBot」
- **THEN** 该通知仍然命中

#### Scenario: 清除搜索

- **WHEN** 用户点击搜索框右侧「清除」
- **THEN** 输入框与过滤词同时清空，列表恢复当前服务器/来源范围的完整结果

#### Scenario: 无匹配

- **WHEN** 关键词在当前范围内没有命中
- **THEN** 显示「没有匹配的通知」，而不是「收件箱空空如也」

#### Scenario: 与筛选叠加

- **WHEN** 用户先选「提及」再搜索关键词
- **THEN** 只在提及类通知中匹配，日期分组与组头计数只统计命中项

### Requirement: 收件箱按来源静音

客户端 SHALL 允许用户静音一条通知所属的来源（频道/私信/好友请求），静音后该来源的当前与未来通知都不再出现在收件箱，并支持取消静音。

#### Scenario: 静音频道

- **WHEN** 用户点击某条频道通知的「静音」
- **THEN** 该频道的所有通知从收件箱消失，头部未读数与来源计数同步减少

#### Scenario: 静音私信

- **WHEN** 用户静音某条私信通知
- **THEN** 该好友的私信通知不再出现在收件箱

#### Scenario: 未来通知

- **WHEN** 静音后该来源又产生新通知
- **THEN** 新通知同样被收件箱过滤，不出现角标

#### Scenario: 取消静音

- **WHEN** 用户点击「已静音」行中的「来源 ×」
- **THEN** 该来源恢复显示当前通知，列表与计数更新

#### Scenario: 持久化

- **WHEN** 用户重启客户端
- **THEN** 已静音来源仍然生效，直到用户主动取消

#### Scenario: 不改变服务端设置

- **WHEN** 用户在收件箱静音某频道
- **THEN** 只影响收件箱展示，不修改频道通知级别、侧栏角标或提示音

### Requirement: 客户端免打扰时段

客户端 SHALL 允许用户选择夜间免打扰时段，并在时段内抑制消息提示音；未读、收件箱、角标与来电铃声 MUST 不受影响。

#### Scenario: 命中时段

- **WHEN** 本地时间为 23:30，免打扰设置为 22:00–08:00
- **THEN** 收到新消息不播放提示音

#### Scenario: 跨午夜

- **WHEN** 设置为 23:00–07:00 且本地时间为 02:00
- **THEN** 视为免打扰中

#### Scenario: 时段结束

- **WHEN** 设置为 23:00–07:00 且本地时间为 07:00
- **THEN** 恢复正常提示音

#### Scenario: 关闭

- **WHEN** 用户选择「关闭」
- **THEN** 任何时间都按原有提示音规则播放

#### Scenario: 未读与来电

- **WHEN** 处于免打扰时段
- **THEN** 未读数、收件箱与频道角标照常更新，来电铃声仍播放

#### Scenario: 持久化

- **WHEN** 用户选择 22:00–08:00 后重启
- **THEN** 免打扰设置保持，并随偏好导出/导入

### Requirement: 自定义免打扰起止时间

客户端 SHALL 允许用户以整点设置免打扰开始/结束时间，并正确处理跨午夜、全天与旧偏好迁移。

#### Scenario: 自定义时段

- **WHEN** 用户把开始设为 21:00、结束设为 06:00
- **THEN** 本地时间 21:00–05:59 内不播放消息提示音，06:00 起恢复

#### Scenario: 小时回绕

- **WHEN** 开始时间为 00:00 时点击「−」
- **THEN** 变为 23:00；在 23:00 点击「+」回到 00:00

#### Scenario: 全天

- **WHEN** 开始与结束设置为同一小时
- **THEN** 全天免打扰，直到关闭或改成不同时间

#### Scenario: 预设快捷

- **WHEN** 用户点击「22:00–08:00」
- **THEN** 开始/结束时间被填充为该值并自动启用

#### Scenario: 旧偏好迁移

- **WHEN** 偏好文件只有旧的 `dnd_schedule="23-7"`
- **THEN** 导入/启动后等价于启用 23:00–07:00

#### Scenario: 关闭

- **WHEN** 用户点击「关闭」
- **THEN** 保留起止时间但不再抑制提示音，重新点击预设或调整时间即可启用

### Requirement: 免打扰按星期生效

客户端 SHALL 允许用户选择免打扰生效的星期，并仅在日期与时间同时命中时抑制消息提示音。

#### Scenario: 仅工作日

- **WHEN** 用户只勾选周一至周五，时段 22:00–08:00
- **THEN** 周二 23:00 不响提示音；周六 23:00 正常响

#### Scenario: 仅周末

- **WHEN** 用户只勾选周六、周日
- **THEN** 上午时段在周六/周日生效，工作日不生效

#### Scenario: 每天

- **WHEN** 七个日期全部勾选
- **THEN** 状态显示「每天」，行为与旧版本一致

#### Scenario: 未选日期

- **WHEN** 用户取消全部日期
- **THEN** 显示「未选日期」，免打扰不生效；重新勾选任一天自动启用

#### Scenario: 旧偏好

- **WHEN** 偏好文件没有 `dnd_days`
- **THEN** 默认每天，不改变原有免打扰行为

### Requirement: WebPush 真实投递

系统 SHALL 在配置 VAPID 后把新通知异步投递到用户已注册的 WebPush 端点，并清理失效端点；未配置时 MUST 保持只保存端点。

#### Scenario: 已配置投递

- **WHEN** 用户注册有效端点且服务端配置了 VAPID 私钥
- **THEN** 新通知提交后向该端点发送包含 title/body/kind/target 的 JSON，订阅响应 `delivery=webpush`

#### Scenario: 端点失效

- **WHEN** 推送服务返回 404 或 410
- **THEN** 该端点从 `push_endpoints` 自动删除，其他端点不受影响

#### Scenario: 临时失败

- **WHEN** 推送返回 5xx/网络错误
- **THEN** 保留端点并记录日志，通知本身仍已落库

#### Scenario: 未配置 VAPID

- **WHEN** 私钥为空
- **THEN** 订阅仍可保存，但响应 `delivery=demo`，不发起网络请求

#### Scenario: 密钥校验

- **WHEN** 启用投递但订阅缺少 p256dh/auth
- **THEN** 返回 400 `VALIDATION_ERROR`

#### Scenario: 提交后投递

- **WHEN** 通知事务回滚
- **THEN** 不发送推送，避免幽灵提醒

### Requirement: 桌面系统通知

客户端 SHALL 在收到满足提醒条件的频道提及/消息或私信时显示系统通知；当前会话、免打扰、
频道静音与开关关闭时 MUST NOT 弹出。

#### Scenario: 私信通知

- **WHEN** 用户不在该私信会话且未开启免打扰，收到新私信
- **THEN** 系统通知出现，标题为「@好友」，正文为消息摘要

#### Scenario: 频道级过滤

- **WHEN** 频道通知级别为「仅提及」且消息未提及当前用户
- **THEN** 不显示系统通知

#### Scenario: 当前会话

- **WHEN** 用户正停留在收到消息的频道
- **THEN** 不显示系统通知

#### Scenario: 空正文消息

- **WHEN** 收到贴纸/GIF/附件消息
- **THEN** 通知正文显示对应占位（如「[贴纸]」）

#### Scenario: 关闭开关

- **WHEN** 用户关闭「系统通知」或「桌面通知」
- **THEN** 不再弹出系统通知，其他提醒不受影响

### Requirement: 通知点击跳转

系统通知 SHALL 在点击后打开对应会话：频道消息跳到所属服务器与频道，私信跳到对应好友。
跳转 MUST 不依赖用户手动搜索。

#### Scenario: 点击私信通知

- **WHEN** 用户点击「@好友」通知
- **THEN** 客户端切到该私信，按未读位置展示消息，输入框 placeholder 指向该好友

#### Scenario: 点击频道通知

- **WHEN** 用户点击「服务器 · 频道」通知
- **THEN** 客户端切到该服务器的频道，并刷新已读状态与消息

#### Scenario: 会话尚未同步

- **WHEN** 点击时该频道/私信尚未出现在本地映射
- **THEN** 请求保留并在结构刷新后重试，不丢失

#### Scenario: 未安装 terminal-notifier

- **WHEN** 系统没有 terminal-notifier
- **THEN** 仍使用系统通知提醒，但点击不跳转（保持原有行为）

### Requirement: 搜索结果分页

客户端 SHALL 支持加载更多搜索结果；服务端 MUST 正确返回 `has_more`，单来源与多来源一致。
分页 MUST 不重复、不遗漏。

#### Scenario: 超过一页

- **WHEN** 关键词命中 5 条而 limit=2
- **THEN** 首屏返回 2 条且 `has_more=true`

#### Scenario: 继续加载

- **WHEN** 用户点击「加载更多」
- **THEN** 以最后一条命中 id 为 `before` 拉取下一页并追加，结果按 id 去重

#### Scenario: 取完

- **WHEN** 已返回全部命中
- **THEN** `has_more=false`，界面不再显示加载按钮

#### Scenario: 单来源

- **WHEN** 范围仅当前服务器
- **THEN** `has_more` 仍按实际命中数判断，不因只查频道而恒为 false

### Requirement: 消息定时提醒

用户 SHALL 能对频道、私信或群组消息设置 1 分钟至 7 天的提醒；到点 MUST 通过通知中心投递；用户 MUST 能查看与取消待处理提醒。

#### Scenario: 创建提醒

- **WHEN** 用户对一条可见消息选择 10 分钟后提醒
- **THEN** 服务端保存提醒并返回提醒时间与消息摘要

#### Scenario: 不可见消息

- **WHEN** 用户对无权查看的消息创建提醒
- **THEN** 返回 404，不创建提醒

#### Scenario: 取消提醒

- **WHEN** 用户取消自己的待处理提醒
- **THEN** 提醒不再投递，列表中消失

#### Scenario: 到期投递

- **WHEN** 后台扫描到 `remind_at` 已到的提醒
- **THEN** 创建 `reminder` 通知并标记已发送，重复扫描不重复投递

#### Scenario: 群组提醒

- **WHEN** 用户对群组消息设置提醒
- **THEN** 到期通知点击后打开对应群组

#### Scenario: 客户端浮层

- **WHEN** 用户打开消息菜单的「提醒我」
- **THEN** 显示 10 分钟/1 小时/明天预设与该消息的待处理提醒

#### Scenario: 离线

- **WHEN** 离线状态尝试设置提醒
- **THEN** 客户端提示无法设置，不发送请求

### Requirement: 搜索高级操作符

全文搜索 SHALL 支持频道、提及、置顶与日期操作符。

#### Scenario: 按频道过滤

- **WHEN** 查询包含 `in:#频道名`
- **THEN** 只返回名称匹配该频道的结果

#### Scenario: 按提及过滤

- **WHEN** 查询包含 `mentions:成员`
- **THEN** 只返回正文包含 `@成员` 的消息

#### Scenario: 提及当前用户

- **WHEN** 查询包含 `mentions:me`
- **THEN** 使用当前用户的用户名与显示名匹配

#### Scenario: 置顶过滤

- **WHEN** 查询包含 `pinned:true`
- **THEN** 只返回已置顶消息；`pinned:false` 反之

#### Scenario: 日期过滤

- **WHEN** 查询包含 `during:2026-12-01`
- **THEN** 只返回该 UTC 日期创建的消息

#### Scenario: 私信忽略频道

- **WHEN** 私信搜索包含 `in:`
- **THEN** 私信结果被排除

#### Scenario: 客户端离线

- **WHEN** 离线搜索包含 in/mentions/pinned
- **THEN** 本地过滤生效并更新已应用条件标签
