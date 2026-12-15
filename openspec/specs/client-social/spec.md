# client-social Specification

## Purpose

定义好友、分组、屏蔽、私信、消息请求与呼叫面板的真实端点接线，让社交界面不再依赖本地模拟状态，并保证状态与后端一致。

## Requirements

### Requirement: 好友与请求的真实同步

好友页 SHALL 从 `/friends`、`/friends/online`、`/friends/requests` 加载数据；发送/接受/拒绝/删除好友 MUST 调用对应端点，并以响应或 `FRIEND_REQUEST_*` 事件更新列表与角标。

#### Scenario: 接受请求

- **WHEN** 用户在待处理标签点击接受
- **THEN** 请求从待处理消失，好友列表出现对方，双方在线状态可继续更新

#### Scenario: 重复请求

- **WHEN** 后端返回 409（已有待处理请求）
- **THEN** 界面提示「请求已发送」，不新增重复行

#### Scenario: 删除好友

- **WHEN** 用户删除好友成功
- **THEN** 好友从列表与分组中移除，私信会话保留但入口标记为非好友

### Requirement: 好友分组与排序

客户端 SHALL 从 `/friend-groups` 加载分组与人数，新建/重命名/删除/上移下移与移动好友 MUST 调用对应端点；失败时 MUST 回滚本地顺序。

#### Scenario: 移动好友

- **WHEN** 用户把好友移动到某分组
- **THEN** 好友出现在该分组下，分组人数变化，刷新后保持

#### Scenario: 删除分组

- **WHEN** 用户删除仍有成员的分组
- **THEN** 组内好友回到未分组，好友关系不丢失

### Requirement: 屏蔽与可见性

客户端 SHALL 在成员菜单/好友页提供屏蔽与取消屏蔽，调用 `/blocks`。被屏蔽用户的在线状态、好友请求与私信入口 MUST 按后端规则隐藏或拒绝。

#### Scenario: 屏蔽后私信

- **WHEN** 用户尝试给已屏蔽自己的人发私信
- **THEN** 界面显示无权限提示，不创建本地会话

#### Scenario: 取消屏蔽

- **WHEN** 用户在已屏蔽标签取消屏蔽
- **THEN** 该用户从屏蔽列表移除，好友关系（若仍在）恢复展示

### Requirement: 私信与消息请求

私信侧栏 SHALL 从 `/dms` 加载会话、最后一条消息与未读。陌生人首条消息 MUST 进入消息请求；接受后 MUST 创建/复用 DM 并显示首条消息，忽略/删除 MUST 不创建会话。

#### Scenario: 好友私信

- **WHEN** 用户点击好友发起私信
- **THEN** 复用或创建 DM，侧栏出现会话，历史消息来自后端

#### Scenario: 接受消息请求

- **WHEN** 用户接受一条 pending 消息请求
- **THEN** 该请求消失，DM 出现在侧栏，首条消息可见

#### Scenario: 私信未读

- **WHEN** 收到私信 `MESSAGE_CREATE` 且当前不在该会话
- **THEN** 会话未读数加一，侧栏与收件箱角标同步

### Requirement: 呼叫面板的端点状态

呼叫面板 SHALL 调用 `/dms/{id}/call`、`accept`、`decline`、`hangup`，并根据 `CALL_RING/ACCEPT/DECLINE/END` 更新状态。加入房间使用返回的 LiveKit token/URL；Demo 不要求实际音频。

#### Scenario: 发起呼叫

- **WHEN** 用户点击语音呼叫
- **THEN** 面板进入「呼叫中」，对端收到 `CALL_RING`；接听后双方进入「已接通」

#### Scenario: 拒接

- **WHEN** 对端拒接
- **THEN** 发起方显示「已拒绝」并回到空闲，不残留通话状态

#### Scenario: 挂断幂等

- **WHEN** 任一方挂断或重复挂断
- **THEN** 面板关闭，重复调用不报错

### Requirement: 在线状态

客户端 SHALL 把好友/成员的 `status` 与 `PRESENCE_UPDATE` 映射为在线圆点；隐身 MUST 显示为离线，但本人资料仍显示真实设置。

#### Scenario: 好友上线

- **WHEN** 收到好友的 `PRESENCE_UPDATE status=online`
- **THEN** 好友列表与成员栏圆点变为在线，无需刷新

### Requirement: 自定义状态

用户 SHALL 能设置或清除自定义状态，最长 128 字；好友列表、成员列表与资料卡 MUST 展示该状态，实时事件 MUST 更新已加载的好友与成员。

#### Scenario: 设置状态

- **WHEN** 用户在账户设置填写自定义状态并保存
- **THEN** `PATCH /users/@me` 保存，重新获取资料返回相同文本

#### Scenario: 清除状态

- **WHEN** 用户提交空白状态
- **THEN** 服务端保存为空串，展示回退到原有在线文案

#### Scenario: 好友列表

- **WHEN** 好友设置了自定义状态
- **THEN** 好友列表该行显示状态文本

#### Scenario: 成员列表

- **WHEN** 成员设置了自定义状态
- **THEN** 成员列表该行显示状态文本而非默认「正在使用 GPUI Kit」

#### Scenario: 资料卡

- **WHEN** 打开好友或成员资料卡
- **THEN** 优先显示自定义状态

#### Scenario: 实时更新

- **WHEN** 好友修改状态或资料
- **THEN** 客户端收到 `PRESENCE_UPDATE` 并更新好友/成员展示

#### Scenario: 离线回退

- **WHEN** 用户没有自定义状态
- **THEN** 在线显示「正在使用 GPUI Kit」，离线显示「离线」

### Requirement: 资料卡好友备注

客户端 SHALL 在好友资料卡展示并可编辑备注。

#### Scenario: 展示

- **WHEN** 打开好友资料卡
- **THEN** 展示备注或「仅自己可见」占位

#### Scenario: 编辑

- **WHEN** 点击添加/编辑备注
- **THEN** 弹层预填当前备注，Enter 或保存提交

#### Scenario: 清除

- **WHEN** 保存空备注
- **THEN** 备注被清除

#### Scenario: 失败

- **WHEN** 保存失败
- **THEN** 回滚本地备注并显示错误

#### Scenario: 离线

- **WHEN** 离线修改备注
- **THEN** 保留在本地快照

#### Scenario: 多端

- **WHEN** 收到 `FRIEND_NOTE_UPDATE`
- **THEN** 重新拉取备注

### Requirement: 资料卡共同关系

客户端 SHALL 在资料卡展示与对方的共同服务器、共同好友与共同私信。

#### Scenario: 打开资料卡

- **WHEN** 打开他人资料卡
- **THEN** 拉取并展示共同关系

#### Scenario: 本人

- **WHEN** 打开自己的资料卡
- **THEN** 不请求也不展示共同关系

#### Scenario: 名称映射

- **WHEN** 共同服务器/好友有本地名称
- **THEN** 展示名称而非 ID

#### Scenario: 关闭

- **WHEN** 关闭或切换资料卡
- **THEN** 清空旧的共同关系

#### Scenario: 离线

- **WHEN** 离线打开资料卡
- **THEN** 不请求，保持资料卡其它内容

### Requirement: 共同关系跳转

客户端 SHALL 允许从资料卡共同关系跳转。

#### Scenario: 共同服务器

- **WHEN** 点击共同服务器芯片
- **THEN** 切换到该服务器并关闭资料卡

#### Scenario: 共同好友

- **WHEN** 点击共同好友芯片
- **THEN** 打开对方资料卡

#### Scenario: 共同私信

- **WHEN** 展示共同私信数量
- **THEN** 继续保持只读

#### Scenario: 目标不存在

- **WHEN** 本地找不到对应服务器/好友
- **THEN** 点击无副作用
