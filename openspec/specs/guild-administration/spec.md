# guild-administration Specification

## Purpose

定义服务器内部的人员与权限治理：成员资料、踢出与封禁、角色层级、13 项权限矩阵及频道级覆盖。它是所有管理类写接口的统一门禁来源。

## Requirements

### Requirement: 成员列表与服务器昵称

系统 SHALL 向服务器成员返回成员列表，包含用户资料、服务器昵称、角色 id 与在线状态。拥有 `MANAGE_SERVER` 或本人可修改服务器昵称；空字符串 MUST 清除昵称并回退到显示名。

#### Scenario: 成员列表

- **WHEN** 成员请求 `GET /servers/{id}/members`
- **THEN** 返回至少包含 `user_id`、`display_name`、`nickname`、`role_ids`、`status` 的列表，非成员得到 404

#### Scenario: 修改他人昵称

- **WHEN** 无 `MANAGE_SERVER` 的成员尝试修改他人服务器昵称
- **THEN** 系统返回 403 `MISSING_PERMISSION`

#### Scenario: 清除昵称

- **WHEN** 有权限者把某成员昵称设为空串
- **THEN** 该成员展示名回退为账号显示名，数据库 `nickname` 为空串

### Requirement: 踢出与封禁

系统 SHALL 允许具备 `KICK_MEMBERS` 的用户移出成员、具备 `BAN_MEMBERS` 的用户封禁成员。操作 MUST 遵守角色层级：不能操作服务器所有者，也不能操作最高角色不低于自己的成员。封禁 MUST 阻止其通过邀请重新加入。

#### Scenario: 踢出成员

- **WHEN** 管理员踢出角色层级更低的成员
- **THEN** 成员关系与角色关联被删除，该用户收到 `MEMBER_LEAVE`，其已发消息保留

#### Scenario: 层级不足

- **WHEN** 用户尝试踢出或封禁角色 position 高于自己的成员
- **THEN** 系统返回 403 `MISSING_PERMISSION`

#### Scenario: 封禁并删除消息

- **WHEN** 管理员以 `delete_days=3` 封禁成员
- **THEN** 写入 `bans` 记录、删除成员关系，并软删该成员近 3 天在服务器内的消息

#### Scenario: 被封禁者接受邀请

- **WHEN** 处于封禁状态的用户调用 `POST /invites/{code}/accept`
- **THEN** 系统返回 403 `MISSING_PERMISSION`，不恢复成员关系

#### Scenario: 撤销封禁

- **WHEN** 有 `BAN_MEMBERS` 的用户撤销封禁
- **THEN** `bans` 记录被删除，该用户可重新通过邀请加入

### Requirement: 角色 CRUD 与层级

系统 SHALL 支持角色创建、改名、换色、调整 position 与删除。`@everyone` 角色 MUST 不可删除且 position 恒为最低；删除角色 MUST 同时清理成员关联与权限授予记录。

#### Scenario: 新建角色

- **WHEN** 有 `MANAGE_ROLES` 的用户创建角色
- **THEN** 返回按 position 降序可排列的角色对象，并广播 `ROLE_CREATE`

#### Scenario: 修改高于自己的角色

- **WHEN** 用户的最高角色 position 低于目标角色
- **THEN** 系统返回 403 `MISSING_PERMISSION`

#### Scenario: 删除 @everyone

- **WHEN** 任何用户尝试删除 `is_everyone=true` 的角色
- **THEN** 系统返回 409 `CONFLICT`，角色保留

#### Scenario: 删除角色

- **WHEN** 管理员删除普通角色
- **THEN** 该角色的 `member_roles`、`permission_grants` 一并删除，持有者权限即时重算

### Requirement: 角色授予与移除

系统 SHALL 以 `assigned: bool` 幂等地授予或移除成员角色。授予 MUST 校验操作者可管理的角色范围，且不得把角色授予非本服务器成员。

#### Scenario: 授予角色

- **WHEN** 管理员把低于自己的角色授予成员
- **THEN** 写入成员角色关联，成员收到 `MEMBER_UPDATE`，其权限立即生效

#### Scenario: 重复授予

- **WHEN** 对已持有该角色的成员再次授予
- **THEN** 返回成功且不产生重复关联

#### Scenario: 授予非成员

- **WHEN** 管理员向不在服务器内的用户授予角色
- **THEN** 系统返回 404 `NOT_FOUND`

### Requirement: 权限矩阵读写

系统 SHALL 提供角色 × 19 项权限的三态矩阵（`inherit/allow/deny`）。读取 MUST 只返回非 `inherit` 的项；写入 MUST 要求 `MANAGE_ROLES`（所有者短路），并拒绝未知权限名。

#### Scenario: 读取矩阵

- **WHEN** 管理员请求 `GET /servers/{id}/permissions`
- **THEN** 返回仅含显式 allow/deny 的角色-权限对，未出现的项视为 inherit

#### Scenario: 批量写入

- **WHEN** 管理员提交多项 allow/deny
- **THEN** 系统在一个事务内覆盖写并广播一次 `PERMISSIONS_UPDATE`

#### Scenario: 未知权限

- **WHEN** 请求体包含不在 19 项清单里的权限名
- **THEN** 系统返回 400 `VALIDATION_ERROR`，整个批次不落库

### Requirement: 频道级权限覆盖

系统 SHALL 支持按频道覆盖角色权限（`inherit/allow/deny`）。有效权限 MUST 按 `@everyone 基线 → 角色叠加 → 频道覆盖 → 所有者短路` 计算；`VIEW_CHANNEL` 被拒绝时 MUST 以 404 隐藏频道。

#### Scenario: 拒绝查看频道

- **WHEN** 某角色在频道上被 deny `VIEW_CHANNEL`
- **THEN** 该角色成员读取频道、消息与搜索该频道均得到 404

#### Scenario: 覆盖优先于服务器级

- **WHEN** 服务器级 allow `SEND_MESSAGES` 但频道级 deny `SEND_MESSAGES`
- **THEN** 该成员发送消息返回 403 `MISSING_PERMISSION`

#### Scenario: 所有者短路

- **WHEN** 服务器所有者访问被 deny 的频道
- **THEN** 仍拥有全部权限，不被覆盖影响

#### Scenario: 写覆盖的权限

- **WHEN** 无 `MANAGE_CHANNELS` 的用户调用 `PUT /channels/{id}/overrides`
- **THEN** 系统返回 403 `MISSING_PERMISSION`

### Requirement: 服务器验证等级

服务器 SHALL 支持 0–3 级发言验证；不满足条件的成员发送消息 MUST 被拒绝并说明原因。

#### Scenario: 邮箱验证

- **WHEN** 等级为 1 且成员邮箱未验证
- **THEN** 发送消息返回 403，验证邮箱后可发送

#### Scenario: 账号时长

- **WHEN** 等级为 2 或 3 且账号注册不足 5/10 分钟
- **THEN** 返回 403，达到时长后可发送

#### Scenario: 默认不限制

- **WHEN** 等级为 0
- **THEN** 所有有 SEND_MESSAGES 的成员正常发送

#### Scenario: 配置权限

- **WHEN** 管理员修改验证等级
- **THEN** 需要 MANAGE_SERVER，立即保存并广播服务器更新

#### Scenario: 客户端选择

- **WHEN** 管理员打开服务器概览
- **THEN** 可切换无/低/中/高，当前值高亮；失败回滚

### Requirement: 成员超时

管理员 SHALL 能对成员设置 1 分钟–7 天的超时并解除；超时期间成员 MUST 无法发送消息或添加回应。

#### Scenario: 设置超时

- **WHEN** 管理员对成员设置 10 分钟禁言
- **THEN** 成员记录 `timeout_until`，审计写入，成员列表显示已禁言

#### Scenario: 禁止发言

- **WHEN** 被禁言成员发送频道消息
- **THEN** 返回 403，field=`timeout`，消息不落库

#### Scenario: 禁止回应

- **WHEN** 被禁言成员添加消息回应
- **THEN** 返回 403，不创建回应

#### Scenario: 解除

- **WHEN** 管理员将 minutes 设为 null 或 0
- **THEN** 清除超时，成员恢复发言

#### Scenario: 权限与层级

- **WHEN** 操作者无 KICK_MEMBERS 或目标角色不低于自己
- **THEN** 返回 403

#### Scenario: 自动过期

- **WHEN** 超过 `timeout_until`
- **THEN** 发言限制与列表状态自动失效，无需后台任务

#### Scenario: 客户端菜单

- **WHEN** 右键成员
- **THEN** 可选择 10 分钟/1 小时/1 天禁言或解除

### Requirement: 角色层级排序

管理员 SHALL 能调整角色层级顺序；排序 MUST 遵守操作者的最高角色边界，`@everyone` MUST 保持最低。

#### Scenario: 群主重排

- **WHEN** 群主提交完整角色顺序
- **THEN** 角色 position 按新顺序连续重排，列表按新层级返回

#### Scenario: 管理员边界

- **WHEN** 最高角色 position 为 5 的管理员提交排序
- **THEN** position ≥ 5 的角色保持原位，只有更低角色被重排

#### Scenario: 缺少角色

- **WHEN** 请求未包含全部可移动角色
- **THEN** 返回 400，任何 position 不变

#### Scenario: 没有任何可移动角色

- **WHEN** 操作者最高角色为 0 或不存在可管理角色
- **THEN** 返回 403

#### Scenario: @everyone

- **WHEN** 任何排序请求完成
- **THEN** `@everyone` position 仍为 0

#### Scenario: 客户端顺序

- **WHEN** 用户打开角色设置
- **THEN** 角色按 position 降序展示，而不是按名称排序

#### Scenario: 上移下移

- **WHEN** 用户点击角色行上移或下移
- **THEN** 本地顺序立即变化并提交；失败时回滚并提示

#### Scenario: 成功刷新

- **WHEN** 排序提交成功
- **THEN** 客户端重新拉取角色与成员权限，成员分组顺序同步更新

### Requirement: 角色拖拽排序

管理员 SHALL 能拖拽角色行调整层级；拖拽 MUST 与按钮排序共享同一套服务端校验与失败回滚。

#### Scenario: 拖拽到目标行

- **WHEN** 用户把角色 A 拖到角色 B 所在行
- **THEN** A 插入 B 的位置，顺序立即更新并提交

#### Scenario: 向上拖拽

- **WHEN** 用户把较低角色拖到较高角色行
- **THEN** 角色移动到目标位置，其他角色相对顺序保持

#### Scenario: 拖拽失败

- **WHEN** 服务端因层级边界拒绝排序
- **THEN** 客户端恢复拖拽前顺序并提示失败

#### Scenario: 顶部固定

- **WHEN** 管理员尝试通过拖拽把角色提升到高于自己的位置
- **THEN** 服务端保持顶部角色不变并返回错误

#### Scenario: 按钮回退

- **WHEN** 用户无法使用鼠标拖拽
- **THEN** 仍可通过上移/下移按钮完成同一排序

### Requirement: 角色图标

角色 SHALL 支持 emoji 或短文本图标；图标 MUST 在角色列表与成员分组中展示。

#### Scenario: 创建带图标角色

- **WHEN** 管理员创建角色并提交图标
- **THEN** 角色列表、成员分组与 ROLE_CREATE 事件携带该图标

#### Scenario: 修改图标

- **WHEN** 管理员修改角色图标
- **THEN** 角色列表与成员分组立即刷新为新的图标

#### Scenario: 清空图标

- **WHEN** 管理员提交空图标
- **THEN** 图标被清除，列表回退到颜色圆点

#### Scenario: 长度限制

- **WHEN** 图标超过 32 字符
- **THEN** 返回校验错误

#### Scenario: @everyone

- **WHEN** 管理员为 @everyone 设置图标
- **THEN** 图标生效，但角色仍不可删除且位置保持最低

### Requirement: 频道权限向导

管理员 SHALL 能从频道菜单打开权限向导，为角色设置频道级权限覆盖，并在保存后即时生效。

#### Scenario: 打开向导

- **WHEN** 管理员在频道菜单选择「频道权限」
- **THEN** 弹层加载该频道的覆盖并默认选中第一个角色

#### Scenario: 设置允许

- **WHEN** 管理员把某角色的「发送消息」设为允许并保存
- **THEN** 该角色在该频道获得发送权限

#### Scenario: 设置拒绝

- **WHEN** 管理员把某角色的「查看频道」设为拒绝并保存
- **THEN** 该角色无法查看该频道

#### Scenario: 继承

- **WHEN** 管理员把某项设为继承并保存
- **THEN** 对应覆盖记录被删除，回退到服务器级权限

#### Scenario: 重置

- **WHEN** 管理员点击重置
- **THEN** 当前角色的六项频道权限全部回到继承

#### Scenario: 越权

- **WHEN** 无 `MANAGE_CHANNELS` 的用户保存
- **THEN** 服务端返回 403，客户端显示错误且不修改本地状态

#### Scenario: 角色层级

- **WHEN** 管理员尝试修改高于自己的角色覆盖
- **THEN** 服务端返回 403，覆盖保持不变

#### Scenario: 实时同步

- **WHEN** 覆盖保存成功
- **THEN** 客户端刷新覆盖并提示成功

### Requirement: 频道权限预设模板

频道权限向导 SHALL 提供只读、禁止发言、开放讨论、私密频道四个快捷模板，模板 MUST 只修改当前角色并需保存后生效。

#### Scenario: 套用只读

- **WHEN** 管理员点击「只读」
- **THEN** 六个本地状态变为只读模板，提示需保存

#### Scenario: 套用开放讨论

- **WHEN** 管理员点击「开放讨论」
- **THEN** 查看、发送、反应、附件、连接语音均为允许，管理消息保持继承

#### Scenario: 私密频道

- **WHEN** 管理员点击「私密频道」
- **THEN** 查看、发送、反应、附件、连接语音均为拒绝

#### Scenario: 未保存

- **WHEN** 套用模板后直接关闭弹层
- **THEN** 服务端权限不变

#### Scenario: 微调

- **WHEN** 套用模板后手动修改某一项并保存
- **THEN** 保存结果为微调后的状态

#### Scenario: 重置

- **WHEN** 管理员点击「重置」
- **THEN** 六项全部回到继承，不保留模板状态

### Requirement: 权限键位与成员权限检查

客户端权限矩阵 MUST 使用与服务端一致的权限键；管理员 SHALL 能检查成员在当前频道的最终权限。

#### Scenario: 键位一致

- **WHEN** 客户端读取或写入角色权限矩阵
- **THEN** 19 项权限键（含 `USE_SOUNDBOARD`）与服务端 `ALL_PERMISSIONS` 完全一致

#### Scenario: 查看成员权限

- **WHEN** 管理员在成员菜单选择「查看频道权限」
- **THEN** 弹层显示角色来源与当前频道最终权限

#### Scenario: 频道覆盖生效

- **WHEN** 某角色在某频道被拒绝 `SEND_MESSAGES`
- **THEN** 权限检查结果不包含 `SEND_MESSAGES`

#### Scenario: 越权检查

- **WHEN** 无 `MANAGE_CHANNELS` 和 `MANAGE_ROLES` 的成员调用检查接口
- **THEN** 返回 403

#### Scenario: 非成员

- **WHEN** 目标用户不是服务器成员
- **THEN** 返回 404

### Requirement: 角色权限预设

权限页 SHALL 提供只读、成员、版主、管理员四个角色模板，套用后 MUST 批量保存当前角色的 19 项权限。

#### Scenario: 套用成员

- **WHEN** 管理员点击「成员」模板
- **THEN** 查看、邀请、发送、提及、语音连接与发言允许，管理类保持继承

#### Scenario: 套用版主

- **WHEN** 管理员点击「版主」模板
- **THEN** 在成员基础上允许管理消息、语音治理、使用音板、Stage 发言与移出/封禁成员

#### Scenario: 套用管理员

- **WHEN** 管理员点击「管理员」模板
- **THEN** 19 项权限全部允许

#### Scenario: 微调

- **WHEN** 套用模板后手动修改某项
- **THEN** 保存结果以微调后的状态为准

#### Scenario: 离线

- **WHEN** 客户端离线时套用模板
- **THEN** 只更新本地矩阵并提示未同步

### Requirement: 频道权限变更预览

管理员 SHALL 能在保存频道覆盖前预览受影响成员与权限变化。

#### Scenario: 预览发送权限恢复

- **WHEN** 某角色当前被拒绝发送，拟议改为继承
- **THEN** 预览列出该角色成员，并显示发送消息「未授予 → 允许」

#### Scenario: 预览查看权限拒绝

- **WHEN** 拟议拒绝查看频道
- **THEN** 预览显示成员查看频道「允许 → 未授予」

#### Scenario: 无变化

- **WHEN** 拟议覆盖与现状一致
- **THEN** 返回空影响列表

#### Scenario: 本地修改

- **WHEN** 预览后修改任一权限
- **THEN** 旧预览被清除，需重新预览

#### Scenario: 越权

- **WHEN** 无 `MANAGE_CHANNELS` 的用户请求预览
- **THEN** 返回 403

### Requirement: 频道权限批量应用

管理员 SHALL 能把一组频道权限覆盖一次应用到多个频道。

#### Scenario: 批量应用到两个频道

- **WHEN** 管理员选择两个频道并应用当前角色的六项设置
- **THEN** 两个频道都写入相同覆盖

#### Scenario: 目标频道无权限

- **WHEN** 选择的目标频道缺少 `MANAGE_CHANNELS`
- **THEN** 返回 403，所有频道均不修改

#### Scenario: 无效频道

- **WHEN** 提交不属于该服务器的频道 ID
- **THEN** 返回 400

#### Scenario: 空选择

- **WHEN** 客户端未选择任何频道就点应用
- **THEN** 提示先选择频道，不发送请求

#### Scenario: 成功后清理

- **WHEN** 批量应用成功
- **THEN** 关闭频道选择、清空已选并刷新当前覆盖

### Requirement: 审计日志导出

审计页 SHALL 支持把当前筛选结果导出为 CSV。

#### Scenario: 导出全部

- **WHEN** 管理员点击导出且未选择类别
- **THEN** CSV 包含全部当前日志

#### Scenario: 导出筛选类别

- **WHEN** 已筛选「角色」类别后导出
- **THEN** CSV 只包含角色日志

#### Scenario: 转义

- **WHEN** 详情包含逗号、双引号或换行
- **THEN** CSV 字段正确转义且行数不变

#### Scenario: 空日志

- **WHEN** 没有可导出日志
- **THEN** 提示没有日志，不弹保存框

#### Scenario: 取消保存

- **WHEN** 用户在保存对话框取消
- **THEN** 不写文件、不提示成功

### Requirement: 角色成员批量操作

管理员 SHALL 能一次给多个成员授予或移除同一个角色。

#### Scenario: 全部加入

- **WHEN** 管理员在角色详情点击「全部加入」
- **THEN** 所有未拥有该角色的成员被加入，已拥有的保持不变

#### Scenario: 全部移除

- **WHEN** 管理员点击「全部移除」
- **THEN** 所有拥有该角色的成员被移除

#### Scenario: 非法成员

- **WHEN** 请求包含非服务器成员
- **THEN** 返回 400，不修改任何成员

#### Scenario: 越权

- **WHEN** 无 `MANAGE_ROLES` 或角色高于操作者
- **THEN** 返回 403

#### Scenario: 刷新

- **WHEN** 批量操作成功
- **THEN** 客户端刷新成员与角色分组并提示结果

### Requirement: 权限审计差异报告

系统 SHALL 记录并展示权限变更的结构化前后差异。

#### Scenario: 服务器矩阵变更

- **WHEN** 管理员把角色权限从继承改为允许
- **THEN** 记录 `before=inherit`、`after=allow`

#### Scenario: 频道覆盖变更

- **WHEN** 管理员修改频道覆盖
- **THEN** 记录 scope=channel、频道 id 与差异

#### Scenario: 批量频道覆盖

- **WHEN** 批量应用到多个频道
- **THEN** 每个有变化的频道各记录一条

#### Scenario: 查询

- **WHEN** 打开审核日志页
- **THEN** 返回最近权限差异，含操作者与频道名

#### Scenario: CSV 导出

- **WHEN** 请求差异 CSV
- **THEN** 每项差异一行，含角色、权限、前值与后值

#### Scenario: 权限

- **WHEN** 无 `MANAGE_ROLES` 的成员请求差异
- **THEN** 返回 403

### Requirement: 跨服务器权限模板

管理员 SHALL 能导出与导入服务器权限配置。

#### Scenario: 导出模板

- **WHEN** 管理员导出权限模板
- **THEN** 返回角色、权限状态与频道覆盖

#### Scenario: 导入新角色

- **WHEN** 目标服务器不存在同名角色
- **THEN** 创建角色并应用权限

#### Scenario: 合并角色

- **WHEN** 目标服务器存在同名角色
- **THEN** 复用角色并更新权限

#### Scenario: 频道映射

- **WHEN** 模板引用目标服务器存在的频道名
- **THEN** 应用对应覆盖

#### Scenario: 幂等导入

- **WHEN** 重复导入同一模板
- **THEN** 不创建重复角色，权限保持一致

#### Scenario: 审计

- **WHEN** 导入完成
- **THEN** 记录权限差异并广播权限更新

#### Scenario: 权限

- **WHEN** 无 `MANAGE_ROLES` 的成员导入或导出
- **THEN** 返回 403

### Requirement: 权限模板版本管理

服务器 SHALL 保存多个权限模板版本并可回滚。

#### Scenario: 保存版本

- **WHEN** 同名模板已存在 v1，再次保存
- **THEN** 创建 v2

#### Scenario: 列出版本

- **WHEN** 打开权限页
- **THEN** 按名称与版本倒序展示模板

#### Scenario: 应用版本

- **WHEN** 应用历史版本
- **THEN** 角色、权限与频道覆盖恢复为该快照

#### Scenario: 删除版本

- **WHEN** 删除模板版本
- **THEN** 该版本不再出现在列表

#### Scenario: 快照

- **WHEN** 保存时未传 template
- **THEN** 服务端自动导出当前权限为快照

#### Scenario: 权限

- **WHEN** 无 `MANAGE_ROLES` 的成员保存或应用
- **THEN** 返回 403

### Requirement: 权限模板版本对比

权限页 SHALL 展示历史模板与当前权限的差异。

#### Scenario: 权限变化

- **WHEN** 模板为 allow、当前为 deny
- **THEN** 差异显示该角色与权限从 allow → deny

#### Scenario: 新增角色

- **WHEN** 当前存在模板没有的角色
- **THEN** 返回新增角色列表

#### Scenario: 缺失角色

- **WHEN** 模板存在但当前已删除的角色
- **THEN** 返回缺失角色列表

#### Scenario: 频道覆盖

- **WHEN** 频道覆盖状态不同
- **THEN** 返回频道名、角色、权限与前后状态

#### Scenario: 无差异

- **WHEN** 模板与当前一致
- **THEN** 客户端提示「模板与当前权限一致」

#### Scenario: 权限

- **WHEN** 无 `MANAGE_ROLES` 的成员请求对比
- **THEN** 返回 403

### Requirement: 服务器模板

服务端 SHALL 支持把服务器分类/频道结构保存为可分享模板。

#### Scenario: 保存

- **WHEN** 有 `MANAGE_SERVER` 的成员保存模板
- **THEN** 返回唯一分享码与结构规模

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 保存或列出模板
- **THEN** 返回 403

#### Scenario: 公开摘要

- **WHEN** 按分享码查询
- **THEN** 返回名称、说明、使用次数与结构规模

#### Scenario: 使用

- **WHEN** 创建服务器时提交有效模板码
- **THEN** 按模板铺分类与频道并累加使用次数

#### Scenario: 无效码

- **WHEN** 提交不存在或已删除的模板码
- **THEN** 返回 404

#### Scenario: 删除

- **WHEN** 管理员删除模板
- **THEN** 模板码立即失效

### Requirement: 模板结构预览

公开模板摘要 SHALL 返回分类与频道预览。

#### Scenario: 公开摘要

- **WHEN** 按分享码查询模板
- **THEN** 返回名称、说明、使用次数与 `preview`

#### Scenario: 预览结构

- **WHEN** `preview` 存在
- **THEN** 每项包含分类名与频道名/类型

#### Scenario: 列表接口

- **WHEN** 管理员列出模板
- **THEN** 不携带结构预览

### Requirement: 模板公开目录

服务端 SHALL 提供公开模板目录。

#### Scenario: 默认排序

- **WHEN** 请求模板目录
- **THEN** 按使用次数降序返回

#### Scenario: 搜索

- **WHEN** 提供 `q`
- **THEN** 只返回名称或说明匹配的模板

#### Scenario: 数量

- **WHEN** 提供 `limit`
- **THEN** 返回不超过该数量的模板

#### Scenario: 非法数量

- **WHEN** `limit` 小于 1 或大于 50
- **THEN** 返回 422

### Requirement: 模板应用到已有服务器

服务端 SHALL 把模板结构合并到已有服务器。

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 应用模板
- **THEN** 返回 403

#### Scenario: 补缺失

- **WHEN** 模板包含服务器没有的分类/频道
- **THEN** 创建缺失项并返回数量

#### Scenario: 去重

- **WHEN** 同名分类/频道已存在
- **THEN** 跳过并在 `channels_skipped` 中计数

#### Scenario: 重复应用

- **WHEN** 同一模板再次应用
- **THEN** 不创建重复项

#### Scenario: 使用次数

- **WHEN** 应用成功
- **THEN** 模板使用次数 +1

#### Scenario: 结构刷新

- **WHEN** 应用成功
- **THEN** 推送服务器更新事件

### Requirement: 加入审批

服务端 SHALL 支持服务器开启发现页加入审批。

#### Scenario: 开启

- **WHEN** 管理员设置 `join_approval=true`
- **THEN** 后续发现页加入返回 `pending` 而不直接成为成员

#### Scenario: 重复申请

- **WHEN** 同一用户重复申请
- **THEN** 返回同一条待处理申请

#### Scenario: 通过

- **WHEN** 管理员通过申请
- **THEN** 用户成为成员并收到通知，触发成员加入流程

#### Scenario: 拒绝与重新申请

- **WHEN** 管理员拒绝后用户再次申请
- **THEN** 原记录重置为 pending

#### Scenario: 权限

- **WHEN** 普通成员列出或处理申请
- **THEN** 返回 403

#### Scenario: 关闭

- **WHEN** `join_approval=false`
- **THEN** 发现页加入立即成为成员

### Requirement: 邀请加入审批

服务端 SHALL 对开启审批服务器的邀请加入走申请流程。

#### Scenario: 待审批

- **WHEN** 用户接受开启审批服务器的邀请且不是成员
- **THEN** 创建/复用加入申请并返回 pending

#### Scenario: 重复接受

- **WHEN** 同一用户再次接受同一邀请
- **THEN** 返回同一条申请且不预扣次数

#### Scenario: 通过

- **WHEN** 管理员通过申请
- **THEN** 用户入群、邀请次数 +1 并写入使用记录

#### Scenario: 拒绝

- **WHEN** 管理员拒绝申请
- **THEN** 不消耗邀请次数

#### Scenario: 未开启审批

- **WHEN** 服务器未开启 join_approval
- **THEN** 保持立即加入流程

### Requirement: 拒绝理由与冷却

服务端 SHALL 支持拒绝理由并对再申请施加冷却。

#### Scenario: 拒绝附带原因

- **WHEN** 管理员拒绝申请并填写理由
- **THEN** 记录拒绝理由并在通知中附带

#### Scenario: 冷却拦截

- **WHEN** 被拒用户在 24 小时内从发现页或邀请再次申请
- **THEN** 返回 403 并提示约需等待小时数

#### Scenario: 冷却结束

- **WHEN** 超过 24 小时后再次申请
- **THEN** 复用原记录重置为 pending

#### Scenario: 通过

- **WHEN** 管理员通过申请
- **THEN** 记录决策时间并清空拒绝理由

### Requirement: 模板使用统计

服务端 SHALL 记录模板使用并提供统计。

#### Scenario: 记录使用

- **WHEN** 用模板码创建服务器或把模板合并到服务器
- **THEN** 写入一条使用记录（create/apply）

#### Scenario: 统计接口

- **WHEN** 管理员请求模板统计
- **THEN** 返回总使用、近 30 天与每模板明细及最近使用时间

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 请求统计
- **THEN** 返回 403

#### Scenario: 近 30 天

- **WHEN** 使用记录早于 30 天
- **THEN** 计入总使用但不计入近 30 天

### Requirement: 模板统计明细

服务端 SHALL 在模板统计中返回类型分布与 Top 使用者。

#### Scenario: 类型分布

- **WHEN** 请求模板统计
- **THEN** `by_kind` 包含 create 与 apply 次数

#### Scenario: Top 使用者

- **WHEN** 多个用户使用过模板
- **THEN** `top_users` 按次数降序最多返回 5 位

#### Scenario: 最近使用

- **WHEN** 模板被使用
- **THEN** `last_used_at` 为最近一次使用时间

#### Scenario: 无模板

- **WHEN** 服务器没有保存模板
- **THEN** 返回全 0 且空列表

### Requirement: 模板每日使用趋势

服务端 SHALL 在模板统计中返回最近 14 天每日使用次数。

#### Scenario: 固定长度

- **WHEN** 请求模板统计
- **THEN** `daily` 固定包含最近 14 天（含今天）升序日期

#### Scenario: 缺失补零

- **WHEN** 某天没有使用
- **THEN** 该天 count 为 0

#### Scenario: 统计当天

- **WHEN** 今天有使用
- **THEN** 今天对应项 count 等于当天使用次数

### Requirement: 批量处理加入申请

服务端 SHALL 支持一次处理多条加入申请。

#### Scenario: 批量通过

- **WHEN** 管理员提交 approve 与多个 pending ID
- **THEN** 这些申请通过并入群，返回 approved 数量

#### Scenario: 批量拒绝

- **WHEN** 管理员提交 reject 与理由
- **THEN** pending 申请拒绝并通知申请人，返回 rejected 数量

#### Scenario: 跳过

- **WHEN** 列表含非 pending 或不存在的 ID
- **THEN** 计入 skipped 不报错

#### Scenario: 数量限制

- **WHEN** `request_ids` 为空或超过 50
- **THEN** 返回 422

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 调用
- **THEN** 返回 403

### Requirement: 加入申请分页

服务端 SHALL 分页返回加入申请。

#### Scenario: 首页

- **WHEN** 请求分页且数量超过 limit
- **THEN** 返回前 limit 条、`has_more=true` 与 `total`

#### Scenario: 下一页

- **WHEN** 提供上一页末尾 ID 作为 `before`
- **THEN** 返回更早的记录

#### Scenario: 末页

- **WHEN** 剩余不足一页
- **THEN** `has_more=false`

#### Scenario: 状态过滤

- **WHEN** 指定 `status`
- **THEN** 只返回该状态记录，total 也按状态统计

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER`
- **THEN** 返回 403/404

### Requirement: 入群问题

服务端 SHALL 支持服务器设置最多 3 个入群问题，并在加入申请中记录整组问题与回答快照。

#### Scenario: 设置问题

- **WHEN** 管理员 PATCH `join_question`
- **THEN** 去除首尾空白并保存（≤200 字），同步为首题并写入 `join_questions` 单元素列表

#### Scenario: 发现页申请

- **WHEN** 开启审批且服务器有问题，用户带 `answers` 加入
- **THEN** 申请按当前问题数量记录 `questions` 快照与等长 `answers`（截断/补空），并同步首题到 `question` / `answer`

#### Scenario: 重复申请

- **WHEN** 用户再次申请
- **THEN** 整组覆盖 `questions` 与 `answers` 快照

#### Scenario: 邀请申请

- **WHEN** 用户通过邀请申请加入
- **THEN** 记录全部问题快照，`answers` 为等长空串，`question` / `answer` 保持首题兼容字段

#### Scenario: 管理列表

- **WHEN** 管理员查看待处理或分页的加入申请
- **THEN** 每条返回 `questions` / `answers`，并保留 `question` / `answer` 首题字段

#### Scenario: 多问题设置

- **WHEN** 管理员 PATCH `join_questions` 并传入 1–3 个非空问题（每个 1–200 字）
- **THEN** 去除首尾空白保存有序列表，`join_question` 同步为首题

#### Scenario: 多问题校验

- **WHEN** 传入超过 3 个问题或包含空白/超长问题
- **THEN** 分别返回 422 或 400，且不修改现有问题

#### Scenario: 清空与单题兼容

- **WHEN** 传入 `join_questions: []` 或仅传旧字段 `join_question`
- **THEN** 清空列表并同步首题为空，或按单题列表保存并同步 `join_questions`

### Requirement: 模板目录排序

服务端 SHALL 支持公开模板目录按热门或最新排序。

#### Scenario: 热门

- **WHEN** `sort=popular` 或省略
- **THEN** 按使用次数降序、创建时间倒序

#### Scenario: 最新

- **WHEN** `sort=recent`
- **THEN** 按创建时间倒序

#### Scenario: 非法排序

- **WHEN** `sort` 不在允许值内
- **THEN** 返回 422

### Requirement: 加入申请搜索

客户端 SHALL 在服务器加入申请页提供按申请人、问题或回答搜索申请的过滤入口。

#### Scenario: 过滤加入申请

- **WHEN** 管理员在加入申请搜索框输入关键字
- **THEN** 只显示当前状态筛选下申请人名称、问题或回答包含该关键字（不区分大小写、忽略首尾空白）的申请，拒绝或通过仍作用于对应申请

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的加入申请
- **THEN** 显示「没有匹配的加入申请。」；清空关键字后恢复显示当前状态下的全部申请

### Requirement: 权限模板搜索

客户端 SHALL 在服务器权限页的已保存权限模板列表提供关键词搜索。

#### Scenario: 过滤权限模板

- **WHEN** 管理员在权限模板搜索框输入关键字
- **THEN** 只显示模板名称或创建者包含该关键字（不区分大小写、忽略首尾空白）的模板，对比、应用、删除仍作用于对应模板

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的权限模板
- **THEN** 显示「没有匹配的权限模板。」；清空关键字后恢复显示全部权限模板

### Requirement: 角色列表搜索

客户端 SHALL 在服务器角色页的角色列表提供关键词搜索。

#### Scenario: 过滤角色

- **WHEN** 管理员在角色搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的角色，选择、上移/下移与拖拽排序仍作用于对应角色

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的角色
- **THEN** 显示「没有匹配的角色。」；清空关键字后恢复显示全部角色

### Requirement: 角色成员归属搜索

客户端 SHALL 在角色详情的成员归属列表提供按成员名称搜索的过滤入口。

#### Scenario: 过滤成员

- **WHEN** 管理员在成员归属搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的成员，点击成员行仍可加入或移除当前角色

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的成员
- **THEN** 显示「没有匹配的成员。」；清空关键字后恢复显示全部成员

### Requirement: 权限页角色标签搜索

客户端 SHALL 在服务器权限页的角色标签区提供按角色名称搜索的过滤入口。

#### Scenario: 过滤角色标签

- **WHEN** 管理员在权限页角色搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的角色标签，点击标签仍切换到对应角色的权限配置

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的角色
- **THEN** 显示「没有匹配的角色。」；清空关键字后恢复显示全部角色标签
