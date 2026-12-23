# moderation Specification

## Purpose

定义服务器内的自动审核、消息频率限制与审核日志。它保证在服务端而不是客户端执行拦截，并为管理员提供可追溯的操作记录。

## Requirements

### Requirement: 自动审核规则管理

系统 SHALL 支持自动审核规则的创建、启停、改动作、改触发条件、角色/频道/分类豁免、绝对/每日定时窗口与星期筛选、节假日策略、导入导出与删除。每条规则 MUST 属于一个服务器，动作限定为 `block` 或 `warn`，触发条件限定为 `keyword`、`link`、`mention_spam` 或 `rate`。关键词规则创建时关键词可为空；更新关键词为空 MUST 返回 400。链接规则 MUST 支持允许域名与单条链接上限；提及规则 MUST 支持提及人数阈值；频率规则 MUST 支持消息条数与时间窗；所有规则 MUST 支持最多 20 个角色、频道与分类豁免、可选时间窗口与星期选择，以及 `normal`/`active`/`inactive` 节假日策略。变更后 MUST 广播对应 `AUTOMOD_RULE_*` 事件。

#### Scenario: 新建规则

- **WHEN** 有 `MANAGE_SERVER` 的管理员创建 `action=block` 且含 3 个关键词的规则
- **THEN** 返回规则与关键词列表，规则对该服务器后续发送立即生效

#### Scenario: 空关键词

- **WHEN** 创建关键词规则时关键词数组为空
- **THEN** 规则正常创建但不命中任何消息；更新关键词为空数组时返回 400，原关键词保持不变

#### Scenario: 停用规则

- **WHEN** 管理员把规则 `enabled` 改为 false
- **THEN** 该规则不再参与扫描，历史命中记录不变

#### Scenario: 无权限管理

- **WHEN** 无 `MANAGE_SERVER` 的成员调用规则写接口
- **THEN** 系统返回 403 `MISSING_PERMISSION`

### Requirement: 发送时的自动审核

系统 SHALL 在频道消息创建与编辑时执行自动审核扫描。命中 `block` MUST 返回 422 `AUTOMOD_BLOCKED` 且消息不落库；命中 `warn` MUST 正常落库并在响应中返回 `warnings[]`。私信消息不参与服务器规则扫描。

#### Scenario: 拦截命中

- **WHEN** 消息正文包含被 block 规则命中的关键词
- **THEN** 返回 422，附带 `rule_id` 与 `matched_keyword`，消息表与广播中都不出现该消息

#### Scenario: 警告命中

- **WHEN** 消息只命中 warn 规则
- **THEN** 消息正常创建，响应额外包含 `warnings`，其他成员正常收到 `MESSAGE_CREATE`

#### Scenario: 编辑命中

- **WHEN** 用户把已发布消息编辑为含 block 关键词的正文
- **THEN** 返回 422，原正文与 `version` 保持不变

#### Scenario: 私信不受服务器规则影响

- **WHEN** 私信正文包含某服务器的 block 关键词
- **THEN** 私信正常发送

### Requirement: 自动审核试跑

系统 SHALL 提供只读试跑接口，返回一段文本命中的规则与关键词，MUST NOT 写库、MUST NOT 广播。

#### Scenario: 试跑命中

- **WHEN** 管理员提交包含两个规则关键词的文本
- **THEN** 返回全部命中项（含动作与关键词），消息与审核日志均无新增

### Requirement: 审核日志查询与清空

系统 SHALL 按服务器保存审核日志，支持按 `kind` 过滤与游标分页，返回按时间倒序且包含操作者与描述。仅服务器所有者可以清空日志；清空 MUST 是硬删除。

#### Scenario: 过滤查询

- **WHEN** 管理员携带 `kind=role&limit=50&before=<id>`
- **THEN** 只返回角色类日志，`has_more` 正确反映是否还有更早记录

#### Scenario: 非所有者清空

- **WHEN** 非 owner 调用 `DELETE /servers/{id}/audit`
- **THEN** 系统返回 403 `MISSING_PERMISSION`，日志保留

#### Scenario: 所有者清空

- **WHEN** 所有者清空日志
- **THEN** 该服务器日志全部删除，其他服务器不受影响

#### Scenario: 日志不可变

- **WHEN** 客户端尝试通过任何端点修改单条日志
- **THEN** 系统不提供该能力，日志内容仅在创建时写入

### Requirement: 管理操作的审计留痕

系统 SHALL 在服务器、频道、角色、成员、邀请、消息删除、加成等管理写操作成功时写入一条审核日志，并广播 `AUDIT_ENTRY_CREATE`。审核写入 MUST 与业务数据处于同一事务。

#### Scenario: 角色变更留痕

- **WHEN** 管理员删除一个角色
- **THEN** 审计日志新增一条 `kind=role` 记录，包含操作者与角色名，实时推送给设置页

#### Scenario: 事务回滚

- **WHEN** 管理操作在写日志后因约束失败回滚
- **THEN** 审核日志一并回滚，不出现「有日志无变更」

### Requirement: 消息发送频率限制

系统 SHALL 对消息与登录接口执行频率限制。超限 MUST 返回 429 `RATE_LIMITED` 并给出 `retry_after` 秒数；限制窗口 MUST 按用户（消息）与来源（登录）独立计数。

#### Scenario: 消息超限

- **WHEN** 同一用户在 5 秒内发送第 6 条消息
- **THEN** 返回 429，`retry_after` 为正整数，第 6 条不落库

#### Scenario: 窗口恢复

- **WHEN** 超过限制窗口后再次发送
- **THEN** 请求成功，计数重新开始

#### Scenario: 登录超限

- **WHEN** 同一来源 1 分钟内第 11 次尝试登录
- **THEN** 返回 429，且不进行密码校验

### Requirement: 发现页加入遵守封禁

公开服务器发现页加入 SHALL 与邀请加入一致地执行封禁检查。

#### Scenario: 被封禁用户

- **WHEN** 被封禁用户请求通过发现页加入
- **THEN** 返回 403，不创建成员关系

#### Scenario: 未封禁用户

- **WHEN** 未封禁用户通过发现页加入
- **THEN** 正常加入并触发欢迎流程

#### Scenario: 历史成员

- **WHEN** 用户已有成员关系但处于封禁状态
- **THEN** 仍然拒绝加入流程

### Requirement: 封禁申诉

被封禁用户 SHALL 能提交申诉；管理员 MUST 能通过或拒绝，通过后解除封禁。

#### Scenario: 提交申诉

- **WHEN** 被封禁用户从发现页加入失败并提交不少于 10 字的申诉
- **THEN** 创建 pending 申诉

#### Scenario: 重复提交

- **WHEN** 同一用户已有 pending 申诉再次提交
- **THEN** 返回已有申诉，不创建重复记录

#### Scenario: 未封禁用户

- **WHEN** 未封禁用户提交申诉
- **THEN** 返回 400

#### Scenario: 管理员通过

- **WHEN** 管理员通过申诉
- **THEN** 删除封禁记录，用户可重新加入，并收到通知

#### Scenario: 管理员拒绝

- **WHEN** 管理员拒绝申诉
- **THEN** 封禁保持，用户收到通知

#### Scenario: 越权处理

- **WHEN** 无 `MANAGE_SERVER` 用户查看或处理申诉
- **THEN** 返回 403

#### Scenario: 客户端入口

- **WHEN** 加入失败提示封禁
- **THEN** 自动打开申诉弹窗

### Requirement: 链接与提及刷屏规则

自动审核 SHALL 支持链接过滤与提及刷屏判定，并复用 `block` / `warn` 动作。

#### Scenario: 外链不在白名单

- **WHEN** 链接规则的允许域名只含 `example.com`，消息包含 `https://evil.net/x`
- **THEN** 规则命中，按动作拦截或警告

#### Scenario: 子域名放行

- **WHEN** 消息链接域名为 `sub.example.com`，白名单含 `example.com`
- **THEN** 规则不命中

#### Scenario: 链接数量超限

- **WHEN** 链接规则 `max_links=2`，消息包含 3 个链接
- **THEN** 规则命中并记录链接数量

#### Scenario: 提及刷屏

- **WHEN** 提及规则 `mention_limit=3`，消息提及 3 人
- **THEN** 规则命中并记录提及次数

#### Scenario: 未达阈值

- **WHEN** 消息提及人数低于阈值且链接合法
- **THEN** 规则不命中

### Requirement: 跨消息频率规则

自动审核 SHALL 支持按成员在服务器内的消息频率触发动作。

#### Scenario: 达到频率上限

- **WHEN** 频率规则为 2 条 / 60 秒，成员已发送 2 条消息后再发第 3 条
- **THEN** 按 `block` 返回 422 或按 `warn` 返回警告

#### Scenario: 未达上限

- **WHEN** 窗口内消息数低于上限
- **THEN** 消息正常发送

#### Scenario: 编辑消息

- **WHEN** 成员编辑已发送消息
- **THEN** 频率规则不参与判定

#### Scenario: 试跑

- **WHEN** 管理员调用自动审核试跑接口
- **THEN** 频率规则因缺少作者上下文而跳过

#### Scenario: 跨频道统计

- **WHEN** 成员在同一服务器的不同频道短时间内连续发言
- **THEN** 频率按服务器汇总统计

### Requirement: 自动审核角色豁免

自动审核 SHALL 支持按服务器角色豁免规则。

#### Scenario: 豁免命中

- **WHEN** 成员拥有规则 `exempt_role_ids` 中的角色并发送命中内容
- **THEN** 该规则跳过，消息正常发送

#### Scenario: 仅豁免指定规则

- **WHEN** 成员只被规则 A 豁免，发送命中规则 B 的内容
- **THEN** 规则 B 仍正常拦截或警告

#### Scenario: 非法角色

- **WHEN** 创建或更新规则时提交不属于当前服务器的角色 id
- **THEN** 返回 400 且规则不变

#### Scenario: 数量限制

- **WHEN** 提交超过 20 个豁免角色
- **THEN** 返回 400

#### Scenario: 试跑

- **WHEN** 管理员调用试跑接口
- **THEN** 没有作者角色上下文，豁免不参与判定

### Requirement: 自动审核频道豁免

自动审核 SHALL 支持按频道豁免规则。

#### Scenario: 豁免频道命中

- **WHEN** 规则豁免频道 A，消息在频道 A 命中内容
- **THEN** 该规则跳过，消息正常发送

#### Scenario: 其他频道不受影响

- **WHEN** 同一规则下消息在频道 B 命中
- **THEN** 规则正常拦截或警告

#### Scenario: 非法频道

- **WHEN** 创建或更新规则时提交不属于当前服务器的频道 id
- **THEN** 返回 400 且规则不变

#### Scenario: 数量限制

- **WHEN** 提交超过 20 个豁免频道
- **THEN** 返回 400

#### Scenario: 试跑

- **WHEN** 管理员调用试跑接口
- **THEN** 没有频道上下文，频道豁免不参与判定

### Requirement: 自动审核分类豁免

自动审核 SHALL 支持按分类豁免规则。

#### Scenario: 分类豁免

- **WHEN** 规则豁免分类 A，消息在分类 A 下频道命中
- **THEN** 该规则跳过

#### Scenario: 分类外频道

- **WHEN** 消息在未豁免分类的频道命中
- **THEN** 规则正常拦截或警告

#### Scenario: 非法分类

- **WHEN** 提交不属于当前服务器的分类 id
- **THEN** 返回 400

### Requirement: 自动审核规则导入导出

管理员 SHALL 能导出规则 JSON 并导入到服务器。

#### Scenario: 导出

- **WHEN** 管理员导出规则
- **THEN** 返回版本、规则名称、触发条件、配置与关键词

#### Scenario: 导入

- **WHEN** 导入合法规则列表
- **THEN** 新规则创建并广播

#### Scenario: 重名跳过

- **WHEN** 导入的规则名已存在
- **THEN** 该条跳过，返回 skipped 计数

#### Scenario: 跨服引用

- **WHEN** 导入规则引用了目标服务器不存在的角色/频道/分类
- **THEN** 仅丢弃这些引用，其余配置导入

#### Scenario: 数量限制

- **WHEN** 一次导入超过 50 条
- **THEN** 返回 422

### Requirement: 自动审核定时生效

自动审核 SHALL 支持规则在指定时间窗口内生效。

#### Scenario: 尚未开始

- **WHEN** 规则 `active_from` 晚于当前时间
- **THEN** 规则跳过，消息正常发送

#### Scenario: 已结束

- **WHEN** 规则 `active_until` 早于当前时间
- **THEN** 规则跳过

#### Scenario: 窗口内

- **WHEN** 当前时间位于 `active_from` 与 `active_until` 之间
- **THEN** 规则正常拦截或警告

#### Scenario: 长期生效

- **WHEN** 两个时间都为空
- **THEN** 规则不受时间限制

#### Scenario: 非法时间

- **WHEN** 时间不是 ISO 8601 或生效时间不早于结束时间
- **THEN** 返回 400

#### Scenario: 导入校验

- **WHEN** 导入规则包含非法时间窗口
- **THEN** 整个导入返回 400，不创建部分规则

### Requirement: 自动审核每日重复时段

自动审核 SHALL 支持每天重复的生效时段。

#### Scenario: 时段内

- **WHEN** 当前 UTC 时间位于 `daily_from` 与 `daily_until` 之间
- **THEN** 规则参与扫描

#### Scenario: 时段外

- **WHEN** 当前时间不在每日时段内
- **THEN** 规则跳过

#### Scenario: 跨午夜

- **WHEN** `daily_from=22:00`、`daily_until=06:00` 且当前为 23:00 或 05:00
- **THEN** 规则参与扫描

#### Scenario: 与绝对窗口叠加

- **WHEN** 规则同时配置绝对窗口与每日时段
- **THEN** 只有两者都满足才生效

#### Scenario: 非法配置

- **WHEN** 只填写一个时间、开始等于结束或格式不是 HH:MM
- **THEN** 返回 400

### Requirement: 每日时段按星期筛选

自动审核 SHALL 支持每日时段只在指定星期生效。

#### Scenario: 当天匹配

- **WHEN** 当前 UTC 星期在 `daily_days` 内且时刻在窗口内
- **THEN** 规则参与扫描

#### Scenario: 当天不匹配

- **WHEN** 当前星期不在 `daily_days` 内
- **THEN** 规则跳过

#### Scenario: 不选星期

- **WHEN** `daily_days` 为空
- **THEN** 每日时段每天生效

#### Scenario: 缺少每日时段

- **WHEN** 配置了 `daily_days` 但没有每日开始/结束
- **THEN** 返回 400

#### Scenario: 非法星期

- **WHEN** 提交 0、8 或其他非 1–7 的值
- **THEN** 返回 400

### Requirement: 节假日例外

服务器 SHALL 维护节假日期，并允许规则在节假日改变定时行为。

#### Scenario: 节假日全天生效

- **WHEN** 当天是节假日且规则 `holiday_mode=active`
- **THEN** 忽略每日时段与星期，规则参与扫描（绝对窗口仍判断）

#### Scenario: 节假日停用

- **WHEN** 当天是节假日且规则 `holiday_mode=inactive`
- **THEN** 规则跳过

#### Scenario: 普通策略

- **WHEN** 当天是节假日且规则 `holiday_mode=normal`
- **THEN** 按原时间窗口判断

#### Scenario: 重复日期

- **WHEN** 添加已存在的节假日期
- **THEN** 返回 409

#### Scenario: 数量限制

- **WHEN** 已有 90 个节假日仍添加
- **THEN** 返回 400

### Requirement: 值班联系人

服务器 SHALL 能设置一名值班联系人，用于接收举报提醒。

#### Scenario: 设置值班人

- **WHEN** 管理员选择服务器成员并保存
- **THEN** 返回值班人与备注

#### Scenario: 非成员

- **WHEN** 选择非服务器成员
- **THEN** 返回 400

#### Scenario: 举报通知

- **WHEN** 服务器产生新举报且已设置值班人
- **THEN** 值班人收到 `report_oncall` 通知

#### Scenario: 去重

- **WHEN** 值班人同时具有审核权限
- **THEN** 不再重复发送普通举报通知

#### Scenario: 清除值班

- **WHEN** 管理员清空值班人
- **THEN** 后续举报恢复只通知审核成员

### Requirement: 值班轮班表

服务器 SHALL 能按时间区间安排值班轮班。

#### Scenario: 当前轮班优先

- **WHEN** 当前时间命中某个轮班
- **THEN** 值班联系人返回该轮班成员，来源为 `shift`

#### Scenario: 无轮班回落

- **WHEN** 当前没有命中轮班且设置了兜底值班人
- **THEN** 返回兜底值班人，来源为 `fallback`

#### Scenario: 时间重叠

- **WHEN** 新增轮班与已有轮班区间重叠
- **THEN** 返回 400

#### Scenario: 非法区间

- **WHEN** 结束时间不晚于开始时间或超过 30 天
- **THEN** 返回 400

#### Scenario: 非成员

- **WHEN** 轮班负责人不是服务器成员
- **THEN** 返回 400

#### Scenario: 举报通知

- **WHEN** 产生新举报且当前有轮班
- **THEN** 轮班成员收到 `report_oncall` 通知

#### Scenario: 删除轮班

- **WHEN** 管理员删除当前轮班
- **THEN** 后续举报回落到兜底值班人或普通审核成员

### Requirement: 值班交接提醒

系统 SHALL 在轮班开始与结束时通知值班人，并向下一班发送交接提醒。

#### Scenario: 轮班开始

- **WHEN** 当前时间进入某轮班区间
- **THEN** 该值班人收到「值班开始」通知，且只收到一次

#### Scenario: 轮班结束

- **WHEN** 某轮班结束
- **THEN** 原值班人收到「值班结束」通知，且只收到一次

#### Scenario: 交接给下一班

- **WHEN** 轮班结束且当前解析出不同值班人
- **THEN** 下一班收到「值班交接」通知

#### Scenario: 同人连班

- **WHEN** 结束班次与下一班为同一人
- **THEN** 不发送交接通知

#### Scenario: 兜底值班

- **WHEN** 轮班结束后没有新轮班但设置了兜底值班人
- **THEN** 兜底值班人收到交接通知

#### Scenario: 扫描幂等

- **WHEN** 同一轮班已被通知过开始/结束
- **THEN** 后续扫描不再重复通知

### Requirement: 值班日历视图

值班轮班 SHALL 支持按时间窗查看并标记当前班次。

#### Scenario: 时间窗过滤

- **WHEN** 请求 `GET /servers/{id}/oncall/shifts?days=30`
- **THEN** 只返回与未来 30 天有交集的轮班，按开始时间升序

#### Scenario: 当前班次

- **WHEN** 当前时间落在某轮班区间
- **THEN** 该轮班返回 `active=true`

#### Scenario: 超出时间窗

- **WHEN** 轮班开始时间晚于时间窗
- **THEN** 不出现在结果中

#### Scenario: 客户端分组

- **WHEN** 值班卡片渲染轮班
- **THEN** 按日期分组显示时间、成员、备注与当前标记

### Requirement: 值班日历周/月视图

值班日历 SHALL 支持周与月视图。

#### Scenario: 月视图

- **WHEN** 请求 `GET /servers/{id}/oncall/calendar?days=30`
- **THEN** 返回从今天起 30 个日期，每天都含日期、星期与轮班

#### Scenario: 周视图

- **WHEN** 请求 `days=7`
- **THEN** 返回 7 个日期

#### Scenario: 跨天轮班

- **WHEN** 轮班覆盖多天
- **THEN** 该轮班出现在覆盖的每个日期下

#### Scenario: 空日期

- **WHEN** 某天没有轮班
- **THEN** 返回该日期且轮班数组为空

#### Scenario: 客户端切换

- **WHEN** 用户点击列表/周/月
- **THEN** 按所选视图渲染，当前班次高亮

#### Scenario: 参数范围

- **WHEN** `days` 小于 7 或大于 31
- **THEN** 返回 422

### Requirement: 值班表导出

管理员 SHALL 能导出未来值班表。

#### Scenario: JSON 导出

- **WHEN** 请求未来 30 天导出
- **THEN** 返回服务器信息与轮班数组

#### Scenario: 时间窗

- **WHEN** 指定 `days`
- **THEN** 只包含与该窗口有交集且未结束的轮班

### Requirement: 值班日历订阅

管理员 SHALL 能生成只读 iCal 订阅链接。

#### Scenario: 生成链接

- **WHEN** 管理员生成订阅
- **THEN** 返回一次性的 `.ics` URL，服务端只存哈希

#### Scenario: 订阅访问

- **WHEN** 日历客户端请求有效链接
- **THEN** 返回 VCALENDAR，包含未来 60 天轮班

#### Scenario: 轮换链接

- **WHEN** 再次生成订阅链接
- **THEN** 旧链接立即失效

#### Scenario: 撤销订阅

- **WHEN** 管理员撤销订阅
- **THEN** 当前链接返回 404

#### Scenario: 无效令牌

- **WHEN** 请求不存在的订阅令牌
- **THEN** 返回 404

### Requirement: 值班表 CSV 导出

管理员 SHALL 能导出未来值班表 CSV。

#### Scenario: 导出成功

- **WHEN** 请求 `GET /servers/{id}/oncall/export.csv?days=30`
- **THEN** 返回 `text/csv`，含表头 date/start/end/user/note

#### Scenario: 字段转义

- **WHEN** 备注包含逗号或引号
- **THEN** CSV 字段被正确引号包裹与转义

#### Scenario: 时间窗过滤

- **WHEN** 指定 `days`
- **THEN** 只包含窗口内且未结束的轮班

#### Scenario: 客户端导出

- **WHEN** 管理员点击「导出 CSV」
- **THEN** 当前 30 天轮班以 CSV 复制到剪贴板

### Requirement: 值班历史归档

值班页面 SHALL 能查看已结束的轮班历史。

#### Scenario: 历史列表

- **WHEN** 请求值班历史
- **THEN** 只返回已结束轮班，按结束时间倒序

#### Scenario: 分页

- **WHEN** 使用 `limit` 与 `offset`
- **THEN** 返回对应页，并在还有数据时给出 `next_offset`

#### Scenario: 排除当前

- **WHEN** 轮班尚未结束
- **THEN** 不出现在历史中

#### Scenario: 客户端加载更多

- **WHEN** 点击「加载更多」
- **THEN** 追加下一页历史且保持倒序

#### Scenario: 空历史

- **WHEN** 没有已结束轮班
- **THEN** 返回空数组且 `has_more=false`

### Requirement: 值班历史按成员筛选

值班历史 SHALL 支持按成员过滤。

#### Scenario: 指定成员

- **WHEN** 请求历史并传 `user_id`
- **THEN** 只返回该成员的已结束轮班

#### Scenario: 全部成员

- **WHEN** `user_id` 为空
- **THEN** 返回所有成员的已结束轮班

#### Scenario: 未知成员

- **WHEN** `user_id` 不存在
- **THEN** 返回空数组

#### Scenario: 客户端筛选

- **WHEN** 点击成员 chip
- **THEN** 重置分页并只显示该成员历史

#### Scenario: 分页保持

- **WHEN** 在筛选状态点击「加载更多」
- **THEN** 继续使用当前成员条件

### Requirement: 值班时长统计

值班页面 SHALL 按成员统计窗口内实际值班时长。

#### Scenario: 历史班次

- **WHEN** 某成员在窗口内有已结束轮班
- **THEN** 其完整时长计入统计

#### Scenario: 当前班次

- **WHEN** 某成员正在值班
- **THEN** 只统计从开始到当前的时间，并标记为当前

#### Scenario: 排序

- **WHEN** 返回多人统计
- **THEN** 按分钟数从高到低排序

#### Scenario: 时间窗

- **WHEN** 选择 7/30/90 天
- **THEN** 只统计窗口内的重叠时长

#### Scenario: 无记录

- **WHEN** 窗口内没有轮班
- **THEN** 返回空数组与总时长 0

#### Scenario: 当前人

- **WHEN** 当前时间命中某轮班
- **THEN** `current_user_id` 返回该成员

### Requirement: 值班时长趋势

值班统计 SHALL 提供每日值班时长趋势。

#### Scenario: 每日聚合

- **WHEN** 请求 `days=30`
- **THEN** 返回 30 个日期及每日分钟数、班次数

#### Scenario: 跨午夜拆分

- **WHEN** 轮班跨越午夜
- **THEN** 两天的分钟数按实际重叠拆分

#### Scenario: 今天截断

- **WHEN** 今天尚未结束
- **THEN** 今天只统计到当前时间

#### Scenario: 无值班日

- **WHEN** 某天没有轮班
- **THEN** 返回该日期且分钟为 0

#### Scenario: 客户端趋势图

- **WHEN** 统计卡片渲染趋势
- **THEN** 按每日分钟显示归一化柱状图

### Requirement: 值班负载预警

系统 SHALL 对未来值班覆盖与负载给出预警。

#### Scenario: 无人值班

- **WHEN** 时间窗内存在没有轮班且无兜底值班人的区间
- **THEN** 返回 `gap` 预警与空档列表

#### Scenario: 兜底覆盖

- **WHEN** 设置了兜底值班人
- **THEN** 覆盖率按 100% 计算，不产生 gap 预警

#### Scenario: 单人过载

- **WHEN** 多名成员参与且一人承担 ≥60% 时长
- **THEN** 返回 `overload` 预警

#### Scenario: 长班次

- **WHEN** 单个轮班超过 12 小时
- **THEN** 返回 `long_shift` 预警

#### Scenario: 客户端展示

- **WHEN** 打开值班统计
- **THEN** 显示覆盖率、空档时长与预警列表

### Requirement: 成员审核备注

服务端 SHALL 为管理员提供成员私有审核备注。

#### Scenario: 权限

- **WHEN** 无 `KICK_MEMBERS` 的成员读取或提交备注
- **THEN** 返回 403

#### Scenario: 添加

- **WHEN** 有权限者对存在成员提交 1–500 字正文
- **THEN** 保存并返回作者、时间与正文

#### Scenario: 空正文

- **WHEN** 正文仅空白
- **THEN** 返回 400

#### Scenario: 超长

- **WHEN** 正文超过 500 字
- **THEN** 返回 422

#### Scenario: 目标

- **WHEN** 目标不是服务器成员
- **THEN** 返回 404

#### Scenario: 删除

- **WHEN** 作者或 `MANAGE_SERVER` 删除备注
- **THEN** 记录删除，其它角色删除返回 403

#### Scenario: 审计

- **WHEN** 添加或删除备注
- **THEN** 写入成员类审计日志

### Requirement: 审核备注导出

服务端 SHALL 提供成员审核备注 CSV 导出。

#### Scenario: 权限

- **WHEN** 无 `KICK_MEMBERS` 请求导出
- **THEN** 返回 403

#### Scenario: 内容

- **WHEN** 有权限者导出
- **THEN** 返回 `created_at,author,content` 表头与全部备注

#### Scenario: 转义

- **WHEN** 备注包含逗号、引号或换行
- **THEN** 单元格按 CSV 规则转义

#### Scenario: 文件名

- **WHEN** 下载导出
- **THEN** `Content-Disposition` 带目标用户 ID

### Requirement: 审核备注过滤

服务端 SHALL 支持按作者与时间过滤审核备注。

#### Scenario: 作者

- **WHEN** 指定 `author_id`
- **THEN** 只返回该作者的备注

#### Scenario: 时间

- **WHEN** 指定 `days`
- **THEN** 只返回该时间范围内的备注

#### Scenario: 组合

- **WHEN** 同时指定作者与时间
- **THEN** 两个条件同时生效

#### Scenario: 非法时间

- **WHEN** `days` 为 0 或超过 3650
- **THEN** 返回 422

#### Scenario: 导出

- **WHEN** 导出时带过滤参数
- **THEN** CSV 只包含匹配记录

### Requirement: 模板举报与下架

服务端 SHALL 支持举报并下架公开模板。

#### Scenario: 举报

- **WHEN** 登录用户举报存在模板
- **THEN** 创建待处理举报并通知平台管理员

#### Scenario: 去重

- **WHEN** 同一用户再次举报同一模板
- **THEN** 更新原举报并返回 merged

#### Scenario: 下架

- **WHEN** 管理员选择 takedown
- **THEN** 模板从公开目录/摘要/按码创建中消失

#### Scenario: 恢复

- **WHEN** 管理员恢复模板
- **THEN** 模板重新公开

#### Scenario: 权限

- **WHEN** 非平台管理员访问审核接口
- **THEN** 返回 403

#### Scenario: 驳回

- **WHEN** 管理员选择 reject
- **THEN** 举报标记 rejected，模板保持公开

### Requirement: 全服务器审核备注导出

服务端 SHALL 支持批量查询与导出服务器内全部成员审核备注。

#### Scenario: 权限

- **WHEN** 无 `KICK_MEMBERS` 请求批量接口
- **THEN** 返回 403

#### Scenario: 列表

- **WHEN** 请求全服务器备注
- **THEN** 返回目标成员、作者、时间与正文

#### Scenario: 过滤

- **WHEN** 指定 `author_id` 或 `days`
- **THEN** 只返回匹配记录

#### Scenario: CSV

- **WHEN** 请求 CSV 导出
- **THEN** 返回 `target_id,target_name,created_at,author,content` 并正确转义

### Requirement: 清理旧审核备注

服务端 SHALL 支持按天数清理审核备注。

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 调用清理
- **THEN** 返回 403

#### Scenario: 清理

- **WHEN** 指定天数并执行清理
- **THEN** 删除早于该天数的备注并返回数量

#### Scenario: 保留近期

- **WHEN** 备注在时间范围内
- **THEN** 不被删除

#### Scenario: 非法天数

- **WHEN** 天数小于 1 或大于 3650
- **THEN** 返回 422

### Requirement: 审核备注归档与恢复

服务端 SHALL 支持将成员审核备注归档或恢复，并按归档状态过滤查询。

#### Scenario: 归档与恢复

- **WHEN** 有权限的管理员对审核备注调用 archive 或 restore
- **THEN** 备注 `archived` 分别变为 true 或 false，返回 ID 与最新状态并写入审计日志

#### Scenario: 重复操作幂等

- **WHEN** 对已归档备注再次归档或对未归档备注再次恢复
- **THEN** 请求成功且状态保持不变

#### Scenario: 权限校验

- **WHEN** 非作者且缺少 `MANAGE_SERVER` 的成员尝试归档/恢复
- **THEN** 返回 403；缺少 `KICK_MEMBERS` 同样返回 403

#### Scenario: 不属于目标的备注

- **WHEN** 备注不存在或不属于指定服务器/目标成员
- **THEN** 返回 404

#### Scenario: 归档筛选

- **WHEN** 列表或导出接口携带 `archived=active|archived|all`
- **THEN** 分别仅返回未归档、仅返回已归档、返回全部备注；省略参数默认仅未归档，非法值返回 422

#### Scenario: 响应包含状态

- **WHEN** 查询成员备注或全服务器备注
- **THEN** 每条记录包含 `archived` 布尔字段

#### Scenario: 清理包含已归档

- **WHEN** 管理员按天数清理旧审核备注
- **THEN** 早于截止时间的备注无论是否归档都会被删除

### Requirement: 举报列表搜索

客户端 SHALL 在服务器举报页提供按举报人、原因或补充说明搜索举报的过滤入口。

#### Scenario: 过滤举报

- **WHEN** 管理员在举报页搜索框输入关键字
- **THEN** 只显示当前状态筛选下举报人、原因或补充说明包含该关键字（不区分大小写、忽略首尾空白）的举报，处置操作仍作用于对应举报

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的举报
- **THEN** 显示「没有匹配的举报」；清空关键字后恢复显示当前筛选下的全部举报

### Requirement: 自动审核规则搜索

客户端 SHALL 在服务器自动审核页的规则列表提供关键词搜索。

#### Scenario: 过滤规则

- **WHEN** 管理员在规则搜索框输入关键字
- **THEN** 只显示名称、描述或关键词包含该关键字（不区分大小写、忽略首尾空白）的规则，选择与后续操作仍作用于对应规则

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的规则
- **THEN** 显示「没有匹配的规则」；清空关键字后恢复显示全部规则

### Requirement: 封禁申诉搜索

客户端 SHALL 在服务器申诉列表提供按用户、理由或审核意见搜索申诉的过滤入口。

#### Scenario: 过滤申诉

- **WHEN** 管理员在申诉搜索框输入关键字
- **THEN** 只显示用户名称、申诉理由或审核意见包含该关键字（不区分大小写、忽略首尾空白）的申诉，通过或拒绝仍作用于对应申诉

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的申诉
- **THEN** 显示「没有匹配的申诉。」；清空关键字后恢复显示全部申诉
