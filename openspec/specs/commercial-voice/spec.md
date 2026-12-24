# commercial-voice Specification

## Purpose

建立真实音视频与屏幕共享链路：LiveKit 房间生命周期、客户端采集与渲染、设备控制、弱网重连与服务器侧治理。

## Requirements

### Requirement: 房间生命周期

系统 SHALL 在用户加入语音频道或接受私信通话时创建 LiveKit 房间，在空房或结束时回收。房间名与权限 MUST 由服务端下发。

#### Scenario: 加入频道语音

- **WHEN** 用户点击语音频道
- **THEN** 客户端连接 LiveKit 房间并显示本端与远端参与者

#### Scenario: 空房回收

- **WHEN** 最后一个参与者离开超过 5 分钟
- **THEN** 房间被回收且后续加入重新创建

### Requirement: 音视频采集

客户端 SHALL 支持麦克风、摄像头与屏幕共享，且可独立开关。切换状态 MUST 同步到服务端与所有参与者。

#### Scenario: 开摄像头

- **WHEN** 用户开启摄像头
- **THEN** 其他参与者看到视频流

#### Scenario: 静音

- **WHEN** 用户关闭麦克风
- **THEN** 其他参与者看到静音标记，音频流停止

### Requirement: 设备选择与权限

客户端 SHALL 提供输入/输出设备选择，并在权限缺失时给出可操作提示。

#### Scenario: 麦克风权限拒绝

- **WHEN** 系统拒绝麦克风权限
- **THEN** 客户端提示开启权限，不崩溃

#### Scenario: 切换设备

- **WHEN** 用户选择另一麦克风
- **THEN** 本端流切换且连接保持

### Requirement: 弱网与重连

客户端 SHALL 在 LiveKit 断开后自动重连，并保持 UI 状态一致。重连失败 MUST 明确提示。

#### Scenario: 自动重连

- **WHEN** 网络短暂中断
- **THEN** 客户端重连并恢复音视频

#### Scenario: 服务器静音

- **WHEN** 管理员静音某参与者
- **THEN** 该端麦克风被禁用并收到状态更新

### Requirement: 本端视频预览

客户端 SHALL 在开启摄像头或屏幕共享时显示本端实时预览，并明确标注为本地画面。
预览 MUST 与远端画面共用同一套颜色与方向处理。

#### Scenario: 开启摄像头预览

- **WHEN** 用户在通话/语音频道开启摄像头
- **THEN** 界面以画中画小窗显示本端摄像头画面，标注「你」

#### Scenario: 关闭摄像头

- **WHEN** 用户关闭摄像头
- **THEN** 本地预览立即移除，其他参与者收到摄像头关闭状态

#### Scenario: 屏幕共享预览

- **WHEN** 用户开始屏幕共享
- **THEN** 本端预览切换为屏幕内容，且优先于摄像头画面展示

### Requirement: 多路视频平铺

多人通话中客户端 SHALL 同时展示多位参与者的视频，每格标注参与者名称，
并按「屏幕共享优先、最近更新在前」排序，最多同时展示 6 路。

#### Scenario: 多人同时开摄像头

- **WHEN** 三名及以上参与者开启摄像头
- **THEN** 面板以两列平铺展示各路画面，格内标注名字

#### Scenario: 超出上限

- **WHEN** 可展示画面超过 6 路
- **THEN** 只渲染最近更新的 6 路，并提示剩余数量

#### Scenario: 离开

- **WHEN** 某参与者关闭摄像头或离开
- **THEN** 对应画面格在 2 秒内移除，布局自动重排

### Requirement: 视频码率自适应

客户端 SHALL 按视频来源使用不同的编码上限，并根据本端连接质量自动降档与恢复。

#### Scenario: 弱网降档

- **WHEN** 本端连接质量连续两次为 Poor 或 Lost
- **THEN** 摄像头/屏幕共享以更低码率重新发布，并提示已降低画质

#### Scenario: 网络恢复

- **WHEN** 连接质量连续三次为 Excellent 或 Good
- **THEN** 恢复高档码率，并在提示中说明画质恢复

#### Scenario: 频控

- **WHEN** 距上次档位调整不足 10 秒
- **THEN** 忽略新的调整请求，避免频繁重发

### Requirement: 视频画面聚焦

客户端 SHALL 允许用户把任意一路视频放大查看，并能返回平铺视图。

#### Scenario: 放大某一路

- **WHEN** 用户点击平铺中的某格画面
- **THEN** 该路画面以更大尺寸展示，并标注参与者与来源

#### Scenario: 还原

- **WHEN** 用户点击「还原」或再次点击聚焦画面
- **THEN** 恢复到多路平铺布局

#### Scenario: 目标消失

- **WHEN** 聚焦的参与者离开或关闭摄像头
- **THEN** 自动退出聚焦并回到平铺，不显示空白大图

### Requirement: 屏幕共享目标选择

客户端 SHALL 在开始屏幕共享前枚举可共享的显示器与窗口，并允许用户选择其一。

#### Scenario: 选择窗口共享

- **WHEN** 用户点击屏幕共享并选择某个应用窗口
- **THEN** 仅该窗口内容被发布，其他屏幕区域不出现在对方的画面中

#### Scenario: 选择显示器共享

- **WHEN** 用户选择某个显示器
- **THEN** 该显示器整屏内容被发布，分辨率按最长边 1280 缩放

#### Scenario: 枚举失败回退

- **WHEN** 权限缺失或枚举失败
- **THEN** 界面给出可读提示，并允许回退到整屏共享，不崩溃

#### Scenario: 目标失效

- **WHEN** 选中的窗口在共享开始时已关闭
- **THEN** 提示启动失败并保持未共享状态

### Requirement: 本地预览可拖动

客户端 SHALL 允许用户拖动本端预览小窗，并将其位置限制在视频区域内。

#### Scenario: 拖动预览

- **WHEN** 用户按住预览小窗并移动鼠标
- **THEN** 小窗跟随移动，松手后停在新位置

#### Scenario: 边界约束

- **WHEN** 用户把预览拖向边缘
- **THEN** 小窗保持在可见区域内，不超出画面

### Requirement: 发言者置顶

多路视频 SHALL 优先展示正在发言的参与者，并给出可见标识。

#### Scenario: 有人发言

- **WHEN** 某位开启摄像头的参与者开始说话
- **THEN** 其画面排到平铺前列并带高亮边框

#### Scenario: 停止发言

- **WHEN** 发言结束
- **THEN** 排序恢复为「屏幕共享 > 最近更新」，高亮消失

### Requirement: 屏享码率随尺寸自适应

屏幕共享 SHALL 根据共享区域的分辨率与画质档位计算编码码率。

#### Scenario: 共享小窗口

- **WHEN** 共享一个 640×360 的窗口
- **THEN** 使用较低码率（不低于下限），避免浪费带宽

#### Scenario: 共享大屏

- **WHEN** 共享 1920×1080 显示器
- **THEN** 按像素量提升码率（不超过上限），保证文字清晰

#### Scenario: 弱网降档

- **WHEN** 触发降档
- **THEN** 屏享按低档 bpp 重新计算码率并重新发布

### Requirement: 群通话画面与控制

群聊存在进行中通话时 SHALL 显示通话浮窗；已连接 MUST 提供麦克风、摄像头（视频）、屏幕共享、离开与结束（权限内）；屏幕共享 MUST 支持暂停与恢复；视频宫格 MUST 支持分页与聚焦并标明共享者；发起人与群主 MUST 能管理参与者。

#### Scenario: 视频宫格

- **WHEN** 视频通话已连接且有多路画面
- **THEN** 按 4 路分页展示，提供上一页/下一页与页码，超出分页而非挤压

#### Scenario: 无画面

- **WHEN** 通话中暂无视频帧
- **THEN** 显示参与者头像列表

#### Scenario: 未加入

- **WHEN** 群内有通话但本端未加入
- **THEN** 浮窗显示参与者与「加入通话」，不显示通话控制

#### Scenario: 摄像头/屏幕

- **WHEN** 用户点击摄像头或共享
- **THEN** 引擎相应开关切换，摄像头关闭时移除本地画面

#### Scenario: 结束权限

- **WHEN** 非发起人且非群主
- **THEN** 不显示「结束」，仅可离开

#### Scenario: 聚焦画面

- **WHEN** 用户点击某一路画面
- **THEN** 该路放大为聚焦视图；再次点击还原宫格

#### Scenario: 参与者管理

- **WHEN** 发起人或群主打开参与者列表
- **THEN** 可对他人静音/取消静音或移出；普通成员只看到状态

#### Scenario: 被静音

- **WHEN** 本人被发起人或群主静音
- **THEN** 客户端自动关闭麦克风并显示「已静音」

#### Scenario: 暂停共享

- **WHEN** 用户共享中点击「暂停」
- **THEN** 停止发布并移除本地屏幕画面，控制栏显示「恢复」，服务端状态 `screen=false`

#### Scenario: 恢复共享

- **WHEN** 用户在暂停状态点击「恢复」
- **THEN** 使用上次目标重新发布，无需重新选择，控制栏回到「暂停」

#### Scenario: 停止共享

- **WHEN** 用户在共享或暂停中点击「停止」
- **THEN** 结束共享并清除保存的目标，本地屏幕画面移除

#### Scenario: 共享者标识

- **WHEN** 宫格或聚焦视图展示屏幕/摄像头画面
- **THEN** 叠加「屏幕共享 · 名称」或「摄像头 · 名称」，本地显示为「你」

#### Scenario: 共享聚焦入口

- **WHEN** 通话中存在屏幕共享画面
- **THEN** 浮窗显示共享者与「聚焦」入口，聚焦后显示「还原」

### Requirement: 群通话来电邀请

客户端 SHALL 在其他群发起通话时显示邀请浮层并播放铃声（免打扰除外）；加入 MUST 进入群并加入通话；45 秒未响应 MUST 自动忽略并记录超时。

#### Scenario: 收到邀请

- **WHEN** 用户不在该群，收到 `GROUP_CALL_START`
- **THEN** 右上角显示发起人、群名、人数与 45 秒倒计时，非免打扰时播放铃声

#### Scenario: 加入

- **WHEN** 用户点击「加入」
- **THEN** 打开群聊并连接到通话，铃声停止，服务端邀请标记 accepted

#### Scenario: 忽略

- **WHEN** 用户点击「忽略」
- **THEN** 浮层与铃声关闭，服务端记录 declined，通话不变

#### Scenario: 超时

- **WHEN** 倒计时归零仍未操作
- **THEN** 浮层与铃声自动关闭，服务端记录 timeout

#### Scenario: 通话结束

- **WHEN** 收到同一 call 的 `GROUP_CALL_END`
- **THEN** 邀请自动关闭

#### Scenario: 打开对应群

- **WHEN** 用户手动打开有邀请的群
- **THEN** 邀请与铃声清除，标题栏显示通话状态

### Requirement: 屏幕共享暂停与恢复

语音频道、群通话与私信通话的屏幕共享 SHALL 支持暂停与恢复；暂停 MUST 停止发布并保留上次目标，恢复 MUST 无需重新选择；状态变化 MUST 同步到服务端与其他参与者。

#### Scenario: 暂停共享

- **WHEN** 用户在语音房间共享中点击暂停
- **THEN** 停止发布并移除本地屏幕画面，按钮变为恢复，服务端 `screen=false`

#### Scenario: 恢复共享

- **WHEN** 用户在暂停状态点击恢复
- **THEN** 使用上次目标重新发布，按钮恢复为暂停态

#### Scenario: 停止共享

- **WHEN** 用户在共享或暂停中点击共享按钮
- **THEN** 结束共享并清除保存的目标

#### Scenario: 入口一致

- **WHEN** 用户在语音房间、群通话浮窗或私信通话浮窗操作共享
- **THEN** 三个入口的暂停、恢复、停止语义一致

#### Scenario: 私信通话暂停

- **WHEN** 用户在私信通话共享中点击暂停
- **THEN** 停止发布并同步 `screen=false`，对方不再显示共享中；点击恢复后重新发布

### Requirement: 群通话发言与共享聚焦

群通话参与者列表 SHALL 高亮正在发言的成员；远端首次开始屏幕共享且当前无聚焦时，客户端 MUST 自动聚焦该画面。

#### Scenario: 发言高亮

- **WHEN** `active_speakers` 包含某参与者
- **THEN** 参与者列表对应行显示高亮背景与主文字色

#### Scenario: 自动聚焦共享

- **WHEN** 群通话首次收到远端屏幕共享帧且当前没有聚焦画面
- **THEN** 自动切换到该共享的聚焦视图

#### Scenario: 不打断已有聚焦

- **WHEN** 用户已聚焦其他画面时收到新的共享首帧
- **THEN** 保持当前聚焦不变

#### Scenario: 还原后不重复聚焦

- **WHEN** 用户手动还原自动聚焦的共享画面
- **THEN** 同一路共享不会再次自动聚焦

### Requirement: 频道语音参与者治理

频道语音参与者列表 SHALL 支持管理员静音、取消静音、关闭摄像头、停止共享与移出；操作 MUST 调用服务端治理接口并同步到所有参与者；列表 MUST 展示摄像头与屏幕共享状态；无治理权限的用户 MUST NOT 看到管理按钮。

#### Scenario: 服务器静音

- **WHEN** 管理员点击某参与者的静音按钮
- **THEN** 客户端调用治理接口 `mute`，服务端经 RoomService 静音或回退投影，广播更新

#### Scenario: 取消静音

- **WHEN** 管理员对已静音参与者点击取消静音
- **THEN** 调用 `unmute`，参与者恢复发布，列表图标更新

#### Scenario: 关闭摄像头

- **WHEN** 管理员点击某参与者的摄像头图标
- **THEN** 调用 `camera_off`，被治理端收到 `moderated` 事件并关闭摄像头

#### Scenario: 停止共享

- **WHEN** 管理员点击某参与者的共享图标
- **THEN** 调用 `screen_off`，被治理端停止共享并移除本地屏幕画面

#### Scenario: 移出参与者

- **WHEN** 管理员点击移出
- **THEN** 调用 `remove`，参与者从房间与列表移除；被移出端离开语音

#### Scenario: 操作失败

- **WHEN** 治理接口失败或无权限
- **THEN** 客户端提示错误并重新拉取参与者列表，保持与服务端一致

#### Scenario: 媒体状态展示

- **WHEN** 参与者开启摄像头或共享屏幕
- **THEN** 列表显示摄像头/共享图标

#### Scenario: 演示数据

- **WHEN** 参与者没有服务端 user_id
- **THEN** 不显示治理按钮

#### Scenario: 无权限隐藏

- **WHEN** 当前用户没有 `MANAGE_CHANNELS`
- **THEN** 列表不显示治理按钮，只展示媒体状态

#### Scenario: 权限刷新

- **WHEN** 用户加入语音或重连成功
- **THEN** 客户端拉取语音权限并据此更新按钮可见性

#### Scenario: 普通状态不误判

- **WHEN** 客户端收到不含 `moderated` 的普通语音状态事件
- **THEN** 不自动关闭本端摄像头或共享

### Requirement: 频道语音发言高亮

频道语音参与者列表 SHALL 高亮正在发言的成员，本端与远端使用相同的 `active_speakers` 数据源。

#### Scenario: 远端发言

- **WHEN** `active_speakers` 包含某远端参与者
- **THEN** 该行显示高亮背景与强调色名称

#### Scenario: 本端发言

- **WHEN** `active_speakers` 包含「你」或当前用户显示名
- **THEN** 自己的行显示高亮

### Requirement: 被动静音同步

管理员在频道语音静音某参与者时，被静音客户端 MUST 关闭本地麦克风并停止采集；取消静音 MUST NOT 自动重新开麦。

#### Scenario: 被管理员静音

- **WHEN** 客户端收到 `VOICE_STATE_UPDATE`，自己的 `mic=false`
- **THEN** 本地麦克风状态置为关闭并向引擎发送 `SetMic(false)`

#### Scenario: 已闭麦重复事件

- **WHEN** 本地已经闭麦且再次收到自己的 `mic=false`
- **THEN** 不重复发送引擎指令

#### Scenario: 取消静音

- **WHEN** 管理员取消静音，事件中自己的 `mic=true`
- **THEN** 客户端保持本地状态，不自动开麦

### Requirement: 语音状态断线补偿

语音引擎或网关重连后，客户端 MUST 重新校准语音参与者与治理权限，避免展示过期状态。

#### Scenario: 语音引擎重连

- **WHEN** 客户端收到语音引擎 `Reconnected`
- **THEN** 调用语音状态校准，重新拉取参与者与权限

#### Scenario: 网关恢复

- **WHEN** 网关重连收到 `READY`（含 gap）
- **THEN** 沿用同一校准路径刷新语音房间

#### Scenario: 未加入语音

- **WHEN** 重连时本地没有语音频道
- **THEN** 不发起语音请求，不影响其他同步

#### Scenario: 刷新失败

- **WHEN** 参与者或权限请求失败
- **THEN** 保留现有状态，不弹出阻断性错误

### Requirement: 语音治理审计

语音频道治理操作成功后 MUST 写入服务器审核日志，记录操作者、目标与动作，并可通过 `kind=voice` 查询。

#### Scenario: 静音记录

- **WHEN** 管理员静音某参与者
- **THEN** 审核日志新增 `voice` 条目，detail 包含「静音」与目标显示名

#### Scenario: 关闭摄像头记录

- **WHEN** 管理员关闭某参与者摄像头
- **THEN** 审核日志记录「关闭摄像头」、操作者与目标 user_id

#### Scenario: 移出记录

- **WHEN** 管理员移出参与者
- **THEN** 审核日志记录「移出」及目标

#### Scenario: 无权限

- **WHEN** 非管理员尝试治理
- **THEN** 返回 403 且不写入审核日志

### Requirement: 频道内媒体状态提示

频道语音 SHALL 在远端开始共享屏幕时提示并自动展开语音房间；停止共享与开启摄像头 SHALL 给出状态提示；语音房间 MUST 展示共享与摄像头聚合数量。

#### Scenario: 开始共享

- **WHEN** 远端参与者的 `screen` 从 false 变为 true
- **THEN** 显示「X 开始共享屏幕」并展开语音房间

#### Scenario: 停止共享

- **WHEN** 远端参与者的 `screen` 从 true 变为 false
- **THEN** 显示「X 停止了共享」

#### Scenario: 开启摄像头

- **WHEN** 远端参与者的 `camera` 从 false 变为 true
- **THEN** 显示「X 开启了摄像头」

#### Scenario: 首次快照

- **WHEN** 客户端刚加入房间收到首次参与者快照
- **THEN** 不因已有共享/摄像头状态触发变化提示

#### Scenario: 聚合状态

- **WHEN** 房间内有人共享或开启摄像头
- **THEN** 标题下显示「共享 N」「摄像头 N」，并包含本端状态

### Requirement: 服务器音板

服务器 SHALL 支持管理短音频音效；成员在语音房间播放时 MUST 本地播放并通过 LiveKit 数据通道广播给同房间其他成员。

#### Scenario: 上传音效

- **WHEN** 管理员上传音频附件并命名
- **THEN** 服务端校验 `audio/*` 与 ≤2MB 后保存，列表返回名称、URL 与大小

#### Scenario: 重名音效

- **WHEN** 同一服务器上传同名音效
- **THEN** 返回 409，不覆盖已有音效

#### Scenario: 删除音效

- **WHEN** 管理员删除音效
- **THEN** 音效、附件记录与存储文件被删除

#### Scenario: 无权限管理

- **WHEN** 无 `MANAGE_CHANNELS` 的成员上传或删除
- **THEN** 返回 403

#### Scenario: 房间内播放

- **WHEN** 成员在语音房间点击音效
- **THEN** 本端立即播放，并向房间发布 `soundboard` 数据包

#### Scenario: 远端播放

- **WHEN** 客户端收到 `soundboard` 数据包
- **THEN** 下载并播放音频，同时显示「X 播放了音效」

#### Scenario: 空音板

- **WHEN** 服务器还没有音效
- **THEN** 房间音板显示空状态并提示到服务器设置上传

### Requirement: Stage 频道

服务器 SHALL 支持 Stage 频道：主持人开始活动、成员加入听众或申请发言、主持人允许发言、发起人/管理员结束；听众 MUST 默认闭麦。

#### Scenario: 创建 Stage

- **WHEN** 管理员创建频道并选择 Stage
- **THEN** 频道类型为 stage，可加入语音房间

#### Scenario: 开始活动

- **WHEN** 管理员填写主题开始 Stage
- **THEN** 创建进行中实例，发起人成为发言者，广播 STAGE_UPDATE

#### Scenario: 加入听众

- **WHEN** 成员加入 Stage
- **THEN** 成为听众并自动闭麦

#### Scenario: 申请发言

- **WHEN** 听众申请发言
- **THEN** 进入上麦申请列表，等待主持人

#### Scenario: 允许发言

- **WHEN** 主持人允许某申请者发言
- **THEN** 该成员成为发言者并自动开麦

#### Scenario: 结束

- **WHEN** 发起人或管理员结束 Stage
- **THEN** 状态变为 ended，客户端关闭 Stage 页面状态

#### Scenario: 权限

- **WHEN** 普通成员尝试开始、允许发言或结束
- **THEN** 返回 403

#### Scenario: 状态校准

- **WHEN** 客户端打开 Stage 频道
- **THEN** 拉取当前活动与成员角色

#### Scenario: 广播

- **WHEN** Stage 成员或状态变化
- **THEN** 服务器广播 STAGE_UPDATE，客户端同步发言者与听众

### Requirement: Stage 音频控制

Stage SHALL 根据席位同步麦克风状态。

#### Scenario: 加入听众

- **WHEN** 用户加入 Stage 听众
- **THEN** 服务端将该用户音频轨静音

#### Scenario: 晋升发言者

- **WHEN** 主持人把听众提升为发言者
- **THEN** 服务端解除其音频轨静音，客户端自动打开麦克风

#### Scenario: 降为听众

- **WHEN** 发言者被降为听众
- **THEN** 服务端重新静音，客户端关闭麦克风

#### Scenario: 麦克风控制

- **WHEN** 发言者点击麦克风按钮
- **THEN** 本地采集与服务端状态同步切换

#### Scenario: 结束 Stage

- **WHEN** 主持人结束 Stage
- **THEN** 在房间内的客户端自动退出语音

#### Scenario: 静音失败

- **WHEN** LiveKit RoomService 不可用
- **THEN** 席位变更仍然成功，只记录日志

### Requirement: 按键说话

语音频道 SHALL 支持按住 V 临时开麦。

#### Scenario: 按住说话

- **WHEN** 开启 PTT 且在语音频道按住 V
- **THEN** 麦克风临时开启

#### Scenario: 松开静音

- **WHEN** 松开 V
- **THEN** 麦克风立即静音

#### Scenario: 输入框聚焦

- **WHEN** 正在输入消息并按下 V
- **THEN** 不触发 PTT

#### Scenario: 开启 PTT

- **WHEN** 用户开启按键说话
- **THEN** 当前常开麦克风关闭，后续默认静音

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** PTT 开关保持上次状态

### Requirement: 噪音抑制

语音频道 SHALL 允许开关软件噪音抑制。

#### Scenario: 默认开启

- **WHEN** 用户首次加入语音
- **THEN** 噪音抑制按默认开启下发给音频引擎

#### Scenario: 关闭降噪

- **WHEN** 用户关闭噪音抑制
- **THEN** 音频处理配置立即更新

#### Scenario: 重新开启

- **WHEN** 用户再次开启
- **THEN** 音频处理恢复降噪

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 降噪偏好保持

#### Scenario: 引擎失败

- **WHEN** 音频处理配置失败
- **THEN** 通话继续，只记录日志

### Requirement: 语音消息采样级定位

语音播放 SHALL 在拖动定位时按目标时间精确裁剪。

#### Scenario: 拖动到中间

- **WHEN** 用户把语音进度拖到 12.345 秒
- **THEN** 从该时间点开始播放，而非最近关键帧

#### Scenario: 裁剪成功

- **WHEN** ffmpeg 可用
- **THEN** 生成 Opus 临时片段并从片段开头播放

#### Scenario: 裁剪失败

- **WHEN** ffmpeg 不存在或执行失败
- **THEN** 回退到 ffplay 近似 seek，播放不中断

#### Scenario: 清理

- **WHEN** 片段播放结束或停止
- **THEN** 临时文件被删除

#### Scenario: 倍速

- **WHEN** 定位后保持 1.5× 播放
- **THEN** 片段仍按 atempo 变速播放

### Requirement: 语音转写编辑

语音消息作者 SHALL 能修正转写文本。

#### Scenario: 作者编辑

- **WHEN** 作者提交新的转写文本
- **THEN** payload 更新、版本递增并广播

#### Scenario: 管理员编辑

- **WHEN** 有 `MANAGE_MESSAGES` 的成员编辑
- **THEN** 允许保存

#### Scenario: 越权

- **WHEN** 普通成员编辑他人语音
- **THEN** 返回 403

#### Scenario: 非语音消息

- **WHEN** 对文本消息调用转写接口
- **THEN** 返回 400

#### Scenario: 无变化

- **WHEN** 提交与当前相同的文本
- **THEN** 不递增版本

### Requirement: 语音卡片收藏

语音卡片 SHALL 提供收藏入口。

#### Scenario: 收藏语音

- **WHEN** 点击语音卡片收藏按钮
- **THEN** 复用消息书签，加入或移除收藏

### Requirement: 语音播放列表

语音消息 SHALL 支持加入顺序播放列表。

#### Scenario: 加入列表

- **WHEN** 点击语音卡片「加入列表」
- **THEN** 该语音进入列表，空列表时立即播放

#### Scenario: 自动续播

- **WHEN** 当前语音播放结束
- **THEN** 自动播放列表中的下一条

#### Scenario: 去重

- **WHEN** 同一条语音重复加入
- **THEN** 列表不产生重复项

#### Scenario: 下一首

- **WHEN** 点击「下一首」
- **THEN** 跳过当前项并播放后一条

#### Scenario: 清空

- **WHEN** 点击「清空」
- **THEN** 列表清空，当前播放不被强制停止

#### Scenario: 状态条

- **WHEN** 列表非空
- **THEN** 显示数量、当前标签与控制按钮

### Requirement: 语音消息标签

语音消息 SHALL 支持最多 4 个语义标签。

#### Scenario: 添加标签

- **WHEN** 作者选择「重要」
- **THEN** payload.tags 包含该标签并广播更新

#### Scenario: 移除标签

- **WHEN** 作者再次点击已选标签
- **THEN** 标签从列表移除

#### Scenario: 数量限制

- **WHEN** 已有 4 个标签仍添加
- **THEN** 客户端提示上限，服务端最多保留 4 个

#### Scenario: 长度限制

- **WHEN** 标签超过 12 字
- **THEN** 返回 400

#### Scenario: 非语音消息

- **WHEN** 对文本消息设置标签
- **THEN** 返回 400

#### Scenario: 越权

- **WHEN** 普通成员修改他人语音标签
- **THEN** 返回 403

#### Scenario: 展示

- **WHEN** 语音消息有标签
- **THEN** 卡片显示对应 chips

### Requirement: 语音消息提醒

语音消息 SHALL 支持设置到期提醒。

#### Scenario: 语音预览

- **WHEN** 对语音消息设置提醒
- **THEN** 提醒正文包含时长、标签与转写摘要

#### Scenario: 卡片入口

- **WHEN** 点击语音卡片提醒按钮
- **THEN** 打开提醒弹层并可选择时间

#### Scenario: 到期投递

- **WHEN** 到达提醒时间
- **THEN** 用户收到包含语音摘要的通知

#### Scenario: 取消

- **WHEN** 用户在提醒弹层取消
- **THEN** 该提醒不再投递

### Requirement: 语音消息批量管理

会话 SHALL 提供语音消息批量操作面板。

#### Scenario: 打开面板

- **WHEN** 当前会话存在语音消息
- **THEN** 显示「语音管理」入口与数量

#### Scenario: 多选

- **WHEN** 点击语音行复选框
- **THEN** 该项加入或移出选择

#### Scenario: 全选

- **WHEN** 点击「全选/清空」
- **THEN** 所有语音被选中或全部取消

#### Scenario: 批量转写

- **WHEN** 选中多条并点击「批量转写」
- **THEN** 逐条提交转写请求

#### Scenario: 复制转写

- **WHEN** 点击「复制转写」
- **THEN** 选中语音的作者、时长与转写复制到剪贴板

#### Scenario: 标记重要

- **WHEN** 点击「标记重要」
- **THEN** 选中语音追加「重要」标签，最多 4 个

#### Scenario: 空选择

- **WHEN** 未选择任何语音执行操作
- **THEN** 提示先选择，不发起请求

### Requirement: 语音附件打包导出

语音管理 SHALL 支持批量导出音频与转写。

#### Scenario: 导出全部

- **WHEN** 未选择任何语音点击打包导出
- **THEN** 导出当前会话全部语音

#### Scenario: 导出选中

- **WHEN** 已选择若干语音
- **THEN** 只导出选中项

#### Scenario: 目录与清单

- **WHEN** 选择父目录
- **THEN** 创建 `voice-export-<时间戳>` 目录并写入音频与 `transcripts.md`

#### Scenario: 压缩

- **WHEN** 系统存在 zip 命令
- **THEN** 生成同名 `.zip` 压缩包

#### Scenario: zip 不可用

- **WHEN** zip 执行失败
- **THEN** 保留目录并提示未生成压缩包

#### Scenario: 下载失败

- **WHEN** 某条语音下载失败
- **THEN** 跳过该条，其余继续导出

### Requirement: 音频处理开关

系统 SHALL 支持回声消除、噪音抑制与自动增益三项开关，并持久化用户选择。

#### Scenario: 默认开启

- **WHEN** 用户首次加入语音
- **THEN** 三项音频处理默认开启

#### Scenario: 切换即时生效

- **WHEN** 用户切换任一音频处理开关
- **THEN** 新配置立即下发语音引擎，无需重新加入

#### Scenario: 重连恢复

- **WHEN** 语音断线重连
- **THEN** 客户端重新下发已保存的三项开关

#### Scenario: 硬件优先

- **WHEN** 系统提供硬件音频处理
- **THEN** 优先使用硬件，否则回退软件处理

#### Scenario: 状态展示

- **WHEN** 引擎完成配置
- **THEN** 设置页显示每项当前为硬件、软件或关闭

### Requirement: 语音连接诊断

系统 SHALL 在语音连接期间周期性采集并展示连接质量。

#### Scenario: 周期采样

- **WHEN** 语音已连接
- **THEN** 每 5 秒采集 RTT、音频丢包率、抖动、上下行码率

#### Scenario: 面板展示

- **WHEN** 收到诊断快照
- **THEN** 语音房间面板显示延迟、丢包、抖动与码率

#### Scenario: 首次采样

- **WHEN** 尚未积累足够的字节差分
- **THEN** 码率显示 0，不出现异常峰值

#### Scenario: 统计未就绪

- **WHEN** 丢包计数为负或总包数为 0
- **THEN** 丢包率按 0 处理

#### Scenario: 断开清理

- **WHEN** 用户离开或语音连接失败
- **THEN** 清空诊断与音频处理状态

### Requirement: 摄像头设备选择

系统 SHALL 枚举可用摄像头并允许用户选择，选择结果持久化。

#### Scenario: 枚举设备

- **WHEN** 用户连接语音
- **THEN** 客户端拉取摄像头列表并显示本地化名称

#### Scenario: 切换设备

- **WHEN** 用户切换摄像头且正在发布
- **THEN** 取消旧摄像头轨道并按新设备重新发布

#### Scenario: 记住选择

- **WHEN** 用户重新加入语音
- **THEN** 自动使用上次选择的摄像头

#### Scenario: 设备缺失

- **WHEN** 已保存的摄像头不存在
- **THEN** 回退到第一台可用摄像头或系统默认

#### Scenario: 平台限制

- **WHEN** 平台不支持摄像头发布
- **THEN** 设置页说明仅 macOS 提供原生采集

### Requirement: 摄像头画质

系统 SHALL 提供 480p、720p、1080p 三档采集画质，并按实际分辨率发布。

#### Scenario: 选择画质

- **WHEN** 用户切换画质
- **THEN** 以对应预设重建采集与发布

#### Scenario: 预设回退

- **WHEN** 设备不支持所选预设
- **THEN** 回退到可用预设，并展示实际分辨率

#### Scenario: 码率匹配

- **WHEN** 分辨率提高
- **THEN** 摄像头发布码率按像素量提高并受上限约束

#### Scenario: 弱网降档

- **WHEN** 网络质量下降
- **THEN** 摄像头以更低码率与帧率重新发布

### Requirement: 本端摄像头镜像

系统 SHALL 在本端摄像头预览中水平镜像画面。

#### Scenario: 自拍预览

- **WHEN** 本端摄像头画面显示在语音面板
- **THEN** 画面水平镜像

#### Scenario: 远端画面

- **WHEN** 显示其他参与者摄像头
- **THEN** 保持原始方向

#### Scenario: 屏幕共享

- **WHEN** 显示本端屏幕共享
- **THEN** 不做镜像

### Requirement: 视频网格自适应

系统 SHALL 根据画面数量调整语音房间的视频网格布局。

#### Scenario: 单路画面

- **WHEN** 只有 1 路视频
- **THEN** 使用单列并占满面板宽度

#### Scenario: 多路画面

- **WHEN** 画面增加到 2–4 路或 5–9 路
- **THEN** 分别切换为 2 列或 3 列，单格高度相应缩小

#### Scenario: 超出展示上限

- **WHEN** 画面超过 9 路
- **THEN** 展示前 9 路并提示剩余数量

#### Scenario: 聚焦隐藏平铺

- **WHEN** 某路画面被聚焦
- **THEN** 平铺网格隐藏，只显示聚焦画面

### Requirement: 聚焦画面全屏

系统 SHALL 支持将聚焦画面扩展为覆盖应用窗口的全屏视图。

#### Scenario: 进入全屏

- **WHEN** 已聚焦画面且用户按 `F` 或点击「全屏」
- **THEN** 聚焦画面覆盖整个应用窗口

#### Scenario: 退出全屏

- **WHEN** 用户按 `Esc`、再次按 `F` 或点击「还原」
- **THEN** 返回正常布局

#### Scenario: 目标消失

- **WHEN** 聚焦参与者离开或关闭画面
- **THEN** 自动退出全屏并清理聚焦

#### Scenario: 屏幕共享全屏

- **WHEN** 聚焦的是屏幕共享
- **THEN** 全屏画面按等比完整显示，不裁切

### Requirement: 聚焦画中画

系统 SHALL 在聚焦远端画面时显示本端摄像头画中画。

#### Scenario: 显示画中画

- **WHEN** 聚焦远端画面且本端摄像头已开启
- **THEN** 右下角显示本端摄像头预览

#### Scenario: 切换聚焦

- **WHEN** 用户点击画中画
- **THEN** 聚焦切换到本端摄像头

#### Scenario: 不重复显示

- **WHEN** 聚焦的正是本端摄像头
- **THEN** 不再叠加画中画

#### Scenario: 全屏画中画

- **WHEN** 处于全屏且聚焦远端画面
- **THEN** 全屏层同样显示本端画中画

### Requirement: 屏幕共享帧率

系统 SHALL 提供 10、15、30fps 三档屏幕共享帧率。

#### Scenario: 选择帧率

- **WHEN** 用户选择帧率档位
- **THEN** 原生采集间隔与发布编码帧率使用该档位

#### Scenario: 持久化

- **WHEN** 用户重新加入语音或重启客户端
- **THEN** 恢复上次选择的帧率

#### Scenario: 采集与编码一致

- **WHEN** 共享以 30fps 开始
- **THEN** 采集与编码上限均为 30fps

#### Scenario: 弱网降档

- **WHEN** 网络质量下降
- **THEN** 降低码率但保持所选帧率上限

### Requirement: 共享系统音频

系统 SHALL 支持在屏幕共享时同时发送系统音频。

#### Scenario: 开启系统音频

- **WHEN** 用户开启共享系统音频并开始共享
- **THEN** 发布独立的屏幕共享音频轨道

#### Scenario: 音频格式

- **WHEN** 系统音频开始采集
- **THEN** 以 48kHz 立体声 PCM 切成 10ms 帧发送

#### Scenario: 排除自身

- **WHEN** 客户端自身播放声音
- **THEN** 系统音频采集排除本进程输出

#### Scenario: 停止共享

- **WHEN** 用户停止或暂停共享
- **THEN** 同时取消视频与系统音频轨道

#### Scenario: 音频不可用

- **WHEN** 平台不支持或系统拒绝音频采集
- **THEN** 回退为纯视频共享，视频不受影响

#### Scenario: 弱网重发

- **WHEN** 视频因弱网重新发布
- **THEN** 系统音频轨道保持发布

### Requirement: 屏幕共享区域选择

系统 SHALL 允许用户在共享画面预览上拖拽选择要发布的区域。

#### Scenario: 打开选择器

- **WHEN** 用户正在共享屏幕并点击「区域」
- **THEN** 显示本端共享画面与区域选择器

#### Scenario: 拖拽选区

- **WHEN** 用户在预览上按住并拖动
- **THEN** 实时显示矩形选区，且最小为画面 2%

#### Scenario: 应用选区

- **WHEN** 用户点击「应用选区」
- **THEN** 以该区域重启采集，仅发布选区画面

#### Scenario: 恢复整屏

- **WHEN** 用户点击「恢复整屏」
- **THEN** 取消裁剪并重新发布完整画面

#### Scenario: 尺寸对齐

- **WHEN** 选区换算为像素
- **THEN** 坐标与宽高均为偶数且不越出画面

#### Scenario: 切换目标

- **WHEN** 用户选择新的共享目标
- **THEN** 清空旧区域并从整屏开始

#### Scenario: 停止共享

- **WHEN** 用户停止或暂停共享
- **THEN** 关闭选择器并清空区域

### Requirement: 语音频道文字聊天

系统 SHALL 允许在语音与 Stage 频道收发普通文字消息。

#### Scenario: 点击语音频道

- **WHEN** 用户点击语音频道
- **THEN** 打开该频道聊天并加入语音；再次点击离开但保留聊天

#### Scenario: 发送消息

- **WHEN** 用户在语音频道输入并发送文字
- **THEN** 消息按频道权限、审核与慢速模式正常落库并广播

#### Scenario: 加载历史

- **WHEN** 用户打开语音频道聊天
- **THEN** 拉取与文本频道一致的历史消息

#### Scenario: 频道图标

- **WHEN** 聊天头部显示语音或 Stage 频道
- **THEN** 使用对应语音图标而不是文本井号

#### Scenario: 论坛差异

- **WHEN** 频道是论坛频道
- **THEN** 仍使用帖子，不接受普通消息

### Requirement: 语音频道会话记录

系统 SHALL 在本机记录语音频道的加入时间与停留时长。

#### Scenario: 记录会话

- **WHEN** 用户离开语音或切换到另一个语音频道
- **THEN** 写入一条包含服务器、频道、加入时间与停留时长的记录

#### Scenario: 查看记录

- **WHEN** 用户在语音频道打开「语音记录」
- **THEN** 显示当前频道的记录与进行中的会话

#### Scenario: 上限

- **WHEN** 记录超过 30 条
- **THEN** 丢弃最旧的记录

#### Scenario: 清空

- **WHEN** 用户点击「清空」
- **THEN** 只删除当前频道的记录

#### Scenario: 本地存储

- **WHEN** 用户重启客户端
- **THEN** 历史记录不保证保留（仅本次运行有效）

### Requirement: 逐用户本地静音

系统 SHALL 允许用户只在本机静音指定参与者的音频。

#### Scenario: 本地静音

- **WHEN** 用户点击某参与者的耳机按钮
- **THEN** 本机立即停止播放该参与者音频，其他人的声音不受影响

#### Scenario: 取消静音

- **WHEN** 用户再次点击已静音的参与者
- **THEN** 本机恢复播放该参与者音频

#### Scenario: 不变更服务端状态

- **WHEN** 用户本地静音某参与者
- **THEN** 服务端与其他客户端仍显示该参与者未静音

#### Scenario: 晚订阅

- **WHEN** 已静音的参与者之后才发布音频
- **THEN** 新轨道订阅后立即保持禁用

#### Scenario: 持久化

- **WHEN** 用户重新连接语音或重启客户端
- **THEN** 恢复之前保存的本地静音列表

#### Scenario: 参与者离开

- **WHEN** 被静音的参与者离开频道
- **THEN** 释放其音频轨道，静音偏好保留

#### Scenario: 音量档位

- **WHEN** 当前 SDK 不支持逐轨道音量
- **THEN** 仅提供静音/取消静音，并在文档说明限制

### Requirement: 加入前摄像头预览

系统 SHALL 允许用户在不加入语音频道时预览本端摄像头。

#### Scenario: 打开预览

- **WHEN** 用户在设置页点击摄像头「预览」
- **THEN** 打开实时预览弹层并开始采集，不发布任何轨道

#### Scenario: 权限失败

- **WHEN** 摄像头权限被拒绝或设备不可用
- **THEN** 弹层显示错误原因，不建立预览会话

#### Scenario: 切换设备

- **WHEN** 预览中切换摄像头
- **THEN** 停止旧采集并以新设备重启预览

#### Scenario: 切换画质

- **WHEN** 预览中切换画质
- **THEN** 以新预设重启采集并显示实际分辨率

#### Scenario: 镜像

- **WHEN** 本端预览显示画面
- **THEN** 画面水平镜像

#### Scenario: 加入语音

- **WHEN** 用户加入语音
- **THEN** 独立预览自动关闭，只保留语音房间内预览

#### Scenario: 语音中打开

- **WHEN** 用户已在语音中仍请求独立预览
- **THEN** 提示改用语音房间，不启动第二个摄像头会话

#### Scenario: 平台限制

- **WHEN** 平台没有原生摄像头采集
- **THEN** 返回不支持提示

### Requirement: 麦克风测试

系统 SHALL 允许用户在设置页测试麦克风输入。

#### Scenario: 开始测试

- **WHEN** 用户点击「开始测试」
- **THEN** 开始录音并实时显示电平

#### Scenario: 自动结束

- **WHEN** 录音达到上限（默认 10 秒）
- **THEN** 自动停止并显示时长与峰值

#### Scenario: 手动停止

- **WHEN** 用户再次点击按钮
- **THEN** 立即停止并保留测试结果

#### Scenario: 回放

- **WHEN** 测试完成且用户点击「回放」
- **THEN** 播放本次测试录音

#### Scenario: 权限或设备失败

- **WHEN** 无法采集音频
- **THEN** 显示错误原因，不保留无效结果

#### Scenario: 互斥

- **WHEN** 语音消息正在录制
- **THEN** 麦克风测试不能同时开始，反之亦然

#### Scenario: 离开设置

- **WHEN** 用户关闭设置页
- **THEN** 结束测试录音并释放麦克风

#### Scenario: 开发版权限

- **WHEN** 开发版二进制缺少 TCC 授权
- **THEN** 状态流仍可运行并给出明确的录音失败提示

### Requirement: 语音记录持久化

系统 SHALL 将语音频道会话记录随账号快照保存，并在重启后恢复。

#### Scenario: 保存记录

- **WHEN** 用户离开或切换语音频道
- **THEN** 记录写入账号快照并落盘

#### Scenario: 重启恢复

- **WHEN** 客户端重新启动
- **THEN** 之前的语音记录仍可在对应频道查看

#### Scenario: 旧快照

- **WHEN** 快照中没有 `voice_history` 字段
- **THEN** 以空记录启动，不报错

#### Scenario: 上限

- **WHEN** 恢复的记录超过 30 条
- **THEN** 只保留最新 30 条

#### Scenario: 清空

- **WHEN** 用户清空当前频道记录
- **THEN** 下一次快照保存后不再包含这些记录

### Requirement: 进程内麦克风测试

macOS 构建 SHALL 在应用进程内采集麦克风用于测试，不依赖外部子进程。

#### Scenario: 开始录音

- **WHEN** 用户点击麦克风测试
- **THEN** 应用直接采集系统默认输入并写入 WAV

#### Scenario: 实时电平

- **WHEN** 采集到音频帧
- **THEN** 原生回调把 0–100 电平送入界面

#### Scenario: 停止收尾

- **WHEN** 测试停止或达到时长上限
- **THEN** 移除音频 tap、停止 engine 并完成 WAV 写入

#### Scenario: 权限失败

- **WHEN** 麦克风未授权或没有输入设备
- **THEN** 返回明确错误，不生成无效结果

#### Scenario: 空录音

- **WHEN** 音频文件过小或时长不足
- **THEN** 删除文件并提示没有录到声音

#### Scenario: 回退

- **WHEN** 非 macOS 或未启用 voice feature
- **THEN** 使用 ffmpeg Recorder 完成同样流程

#### Scenario: 打包 App

- **WHEN** 在打包 App 中运行测试
- **THEN** 使用应用自身授权完成真实录音与回放

### Requirement: 语音消息原生录制

macOS 构建 SHALL 在应用进程内采集语音消息，再通过文件转换生成 Ogg Opus。

#### Scenario: 开始录制

- **WHEN** 用户开始录制语音消息
- **THEN** 应用原生采集麦克风并写入临时 WAV

#### Scenario: 实时电平

- **WHEN** 原生采集产生音频帧
- **THEN** 界面继续显示实时电平

#### Scenario: 停止转换

- **WHEN** 用户停止录音
- **THEN** ffmpeg 只读取 WAV 并转换为 Ogg Opus，不访问麦克风

#### Scenario: 预览就绪

- **WHEN** 转换成功
- **THEN** 生成波形与预览草稿，可试听、删除或发送

#### Scenario: 转换失败

- **WHEN** ffmpeg 转换失败或结果为空
- **THEN** 删除临时文件并提示失败，不生成草稿

#### Scenario: 取消录制

- **WHEN** 用户取消录制
- **THEN** 停止采集并删除临时 WAV

#### Scenario: 回退

- **WHEN** 非 macOS 或未启用 voice feature
- **THEN** 仍使用 ffmpeg 直接录制，流程不变

#### Scenario: 打包 App

- **WHEN** 在打包 App 中录制语音消息
- **THEN** 原生授权可完成采集并产出可上传的 Ogg

### Requirement: 群组通话记录

系统 SHALL 记录用户参与的群组语音/视频通话，并与私信通话记录一起展示。

#### Scenario: 接通记录

- **WHEN** 用户发起或加入群组通话并接通
- **THEN** 记录群组名称、语音/视频类型与开始时间

#### Scenario: 离开记录

- **WHEN** 用户离开或结束群组通话
- **THEN** 写入一条包含停留时长的记录

#### Scenario: 远端结束

- **WHEN** 群组通话被其他成员结束
- **THEN** 本端同样写入记录

#### Scenario: 面板展示

- **WHEN** 用户打开通话记录
- **THEN** 群组记录显示「群组 · 语音/视频 · 已接通 · 停留时长」

#### Scenario: 点击跳转

- **WHEN** 用户点击群组通话记录
- **THEN** 打开对应群组会话而不是发起私信呼叫

#### Scenario: 旧记录兼容

- **WHEN** 读取没有群组字段的旧快照
- **THEN** 记录按私信通话展示，不报错

### Requirement: 通话摘要消息

系统 SHALL 在通话结束后向对应会话写入可操作的通话摘要卡片。

#### Scenario: 私信通话结束

- **WHEN** 私信通话挂断或拒接
- **THEN** 会话中写入一条 `type=call` 消息，包含结果与时长

#### Scenario: 群组通话结束

- **WHEN** 群组通话被结束或最后一人离开
- **THEN** 群组会话中写入通话摘要，包含参与者

#### Scenario: 幂等

- **WHEN** 同一通话重复挂断或重复结束
- **THEN** 只生成一条摘要消息

#### Scenario: 卡片展示

- **WHEN** 客户端加载通话摘要
- **THEN** 显示语音/视频图标、结果、时长、参与者与「回拨」

#### Scenario: 回拨私信

- **WHEN** 用户点击私信通话卡片的「回拨」
- **THEN** 对当前私信发起同类型通话

#### Scenario: 回拨群组

- **WHEN** 用户点击群组通话卡片的「回拨」
- **THEN** 加入现有群组通话或发起新的同类型通话

#### Scenario: 旧数据

- **WHEN** 消息没有 call payload 或旧快照缺字段
- **THEN** 按普通消息处理，不影响加载

### Requirement: 响铃超时摘要

系统 SHALL 在私信通话响铃超时后写入一条未接听摘要。

#### Scenario: 超时结束

- **WHEN** 呼叫超过响铃时限仍未接听
- **THEN** 通话置为 timeout 并写入 call 摘要

#### Scenario: 摘要内容

- **WHEN** 客户端加载超时摘要
- **THEN** 卡片显示「未接听」，包含双方参与者

#### Scenario: 幂等

- **WHEN** 超时任务重复扫描同一条呼叫
- **THEN** 只写一条摘要

#### Scenario: 事件顺序

- **WHEN** 超时发生
- **THEN** 仍推送 CALL_END，且摘要消息随后可拉取

### Requirement: 未接来电通知

系统 SHALL 在私信呼叫超时后给被叫方写入未接来电通知。

#### Scenario: 超时通知

- **WHEN** 呼叫超时未接听
- **THEN** 被叫方收到「未接来电」通知

#### Scenario: 通知内容

- **WHEN** 客户端读取通知
- **THEN** 标题为未接来电，正文包含主叫与语音/视频类型

#### Scenario: 实时推送

- **WHEN** 通知写入
- **THEN** 通过 NOTIFICATION_CREATE 推送给被叫方

#### Scenario: 无重复

- **WHEN** 同一呼叫已经超时结束
- **THEN** 不再重复写入通知

### Requirement: 摘要参与者交互

系统 SHALL 允许从通话摘要卡片打开参与者资料。

#### Scenario: 点击参与者

- **WHEN** 用户点击摘要卡片中的参与者名称
- **THEN** 打开该用户资料卡

#### Scenario: 多参与者

- **WHEN** 参与者较多
- **THEN** 名称自动换行展示，不丢失成员

### Requirement: 参与者停留时长

系统 SHALL 在通话摘要中记录并展示每位参与者的停留时长。

#### Scenario: 私信已接通

- **WHEN** 私信通话接通后结束
- **THEN** 两位参与者的时长等于通话时长

#### Scenario: 私信未接通

- **WHEN** 私信通话被拒接或响铃超时
- **THEN** 参与者时长为 0，卡片仍显示未接听/已拒绝

#### Scenario: 群组中途离开

- **WHEN** 成员提前离开群组通话
- **THEN** 其个人时长按加入至离开计算

#### Scenario: 群组结束

- **WHEN** 群组通话结束
- **THEN** 仍在场成员的时长按加入至结束计算

#### Scenario: 卡片展示

- **WHEN** 客户端渲染摘要
- **THEN** 参与者名称后显示个人时长，0 秒不显示时长

#### Scenario: 资料卡

- **WHEN** 用户点击带时长的参与者
- **THEN** 仍打开该用户资料卡

### Requirement: 群组邀请超时

系统 SHALL 在群组通话邀请超时后标记状态并通知被邀请人。

#### Scenario: 邀请超时

- **WHEN** 被邀请人超过时限未响应
- **THEN** 邀请状态变为 timeout

#### Scenario: 未接通知

- **WHEN** 邀请超时
- **THEN** 被邀请人收到「未接群组通话」通知

#### Scenario: 通知内容

- **WHEN** 客户端读取通知
- **THEN** 正文包含群组名、发起人与语音/视频类型

#### Scenario: 实时目标

- **WHEN** 用户点击通知
- **THEN** 打开对应群组会话

#### Scenario: 幂等

- **WHEN** watchdog 重复扫描
- **THEN** 已超时邀请不再重复通知

#### Scenario: 可配置

- **WHEN** 设置 GROUP_CALL_INVITE_TIMEOUT_SECONDS
- **THEN** 超时判定使用该值

### Requirement: 语音使用统计

服务器 SHALL 记录语音频道会话并提供管理员统计。

#### Scenario: 加入与离开

- **WHEN** 用户加入并离开语音频道
- **THEN** 写入一条含加入/离开时间与时长的会话记录

#### Scenario: Webhook 关闭

- **WHEN** LiveKit 上报参与者离开或房间结束
- **THEN** 为对应参与者补写会话记录

#### Scenario: 统计接口

- **WHEN** 管理员请求近 N 天语音统计
- **THEN** 返回总时长、会话数、独立用户、平均时长、每日趋势与频道排行

#### Scenario: 权限

- **WHEN** 非管理员请求统计
- **THEN** 返回 403

#### Scenario: 设置页展示

- **WHEN** 管理员打开服务器设置「增长」页
- **THEN** 显示语音使用卡片与 7/30/90 天切换

#### Scenario: 空数据

- **WHEN** 期间没有语音会话
- **THEN** 显示空状态，不报错

#### Scenario: 迁移

- **WHEN** 升级数据库
- **THEN** 创建 voice_sessions 并可回滚

### Requirement: 语音统计导出

管理员 SHALL 能把当前时间范围的服务器语音使用统计导出为 CSV。

#### Scenario: 导出入口

- **WHEN** 管理员打开服务器设置「增长」页且已有语音统计
- **THEN** 语音使用卡片显示「导出 CSV」

#### Scenario: 导出内容

- **WHEN** 管理员点击「导出 CSV」并选择保存位置
- **THEN** 生成含表头、总计、每日趋势与频道排行的 CSV 文件

#### Scenario: 字段转义

- **WHEN** 频道名包含逗号、双引号或换行
- **THEN** 该字段按 CSV 规则加引号转义，不破坏列结构

#### Scenario: 无数据

- **WHEN** 当前没有可导出的语音统计
- **THEN** 提示暂无可导出内容且不弹出保存对话框

#### Scenario: 保存结果

- **WHEN** 文件写入成功或失败
- **THEN** 卡片内显示对应提示；取消保存时不提示

### Requirement: 语音峰值与用户排行

服务器语音统计 SHALL 提供峰值并发与 Top 用户。

#### Scenario: 峰值并发

- **WHEN** 管理员请求近 N 天语音统计
- **THEN** 返回该期间同时在线语音人数的峰值

#### Scenario: 交接时刻

- **WHEN** 一名用户离开与另一名用户在同一时间加入
- **THEN** 峰值不把该时刻计为两人同时在线

#### Scenario: Top 用户

- **WHEN** 管理员请求语音统计
- **THEN** 返回按语音时长排序的前 5 名用户及各自会话数与时长

#### Scenario: 用户已删除

- **WHEN** Top 用户对应账号已不存在
- **THEN** 使用用户 ID 作为显示名，不报错

#### Scenario: 空数据

- **WHEN** 期间没有语音会话
- **THEN** 峰值返回 0，Top 用户为空列表

#### Scenario: 客户端展示

- **WHEN** 管理员打开服务器设置「增长」页
- **THEN** 语音卡片显示峰值并发与 Top 用户

### Requirement: 语音统计钻取

管理员 SHALL 能按频道或成员筛选语音统计。

#### Scenario: 按频道筛选

- **WHEN** 管理员请求语音统计并传入 `channel_id`
- **THEN** 总计、每日趋势、频道排行、Top 用户与峰值仅基于该频道会话

#### Scenario: 按成员筛选

- **WHEN** 管理员请求语音统计并传入 `user_id`
- **THEN** 仅统计该成员在服务器语音频道的会话

#### Scenario: 组合筛选

- **WHEN** 同时传入 `channel_id` 与 `user_id`
- **THEN** 返回同时满足两个条件的会话聚合

#### Scenario: 无匹配

- **WHEN** 筛选条件没有匹配会话
- **THEN** 返回 0 总计、0 峰值与空列表，不报错

#### Scenario: 权限

- **WHEN** 非管理员请求筛选后的统计
- **THEN** 返回 403

#### Scenario: 客户端下钻

- **WHEN** 管理员点击语音卡片中的频道或用户行
- **THEN** 应用筛选并重新加载统计，显示可清除的筛选 Chip

### Requirement: 语音最近会话

服务器语音统计 SHALL 返回最近会话明细。

#### Scenario: 返回明细

- **WHEN** 管理员请求语音统计
- **THEN** 返回按离开时间倒序的最近 20 条会话，含用户、频道、加入/离开时间与时长

#### Scenario: 筛选联动

- **WHEN** 请求带有 `channel_id` 或 `user_id`
- **THEN** 最近会话只包含匹配的会话

#### Scenario: 用户已删除

- **WHEN** 会话对应用户已不存在
- **THEN** 使用用户 ID 作为显示名

#### Scenario: 频道已删除

- **WHEN** 会话对应频道已不存在
- **THEN** 使用频道 ID 作为频道名

#### Scenario: 空数据

- **WHEN** 期间没有会话
- **THEN** 最近会话为空列表，设置页显示空状态

#### Scenario: 客户端展示

- **WHEN** 管理员打开语音使用卡片
- **THEN** 在 Top 用户下方看到最近会话列表

### Requirement: 语音会话明细分页

管理员 SHALL 能分页查看语音会话明细。

#### Scenario: 分页

- **WHEN** 管理员请求会话明细并指定 `limit` 与 `offset`
- **THEN** 返回该页会话、总数与回显的分页参数

#### Scenario: 筛选

- **WHEN** 请求带有 `days`、`channel_id` 或 `user_id`
- **THEN** 总数与当前页只包含匹配的会话

#### Scenario: 参数边界

- **WHEN** `limit` 超出 1–50 或 `offset` 为负
- **THEN** 服务端收敛到合法范围并返回实际参数

#### Scenario: 加载更多

- **WHEN** 管理员点击「加载更多」
- **THEN** 客户端按已加载数量请求下一页并追加到列表

#### Scenario: 重置

- **WHEN** 管理员切换时间范围、筛选或服务器
- **THEN** 明细分页重置到第一页

#### Scenario: 权限

- **WHEN** 非管理员请求会话明细
- **THEN** 返回 403

### Requirement: 语音会话明细导出

管理员 SHALL 能把筛选后的全部语音会话明细导出为 CSV。

#### Scenario: 导出全部

- **WHEN** 管理员点击「导出明细 CSV」并选择保存位置
- **THEN** 客户端分页拉取当前筛选下的全部会话并写入 CSV

#### Scenario: 筛选联动

- **WHEN** 当前存在时间范围、频道或成员筛选
- **THEN** 导出的明细只包含匹配的会话

#### Scenario: 分页失败

- **WHEN** 任一分页请求失败
- **THEN** 中止导出、不写入不完整文件，并显示错误提示

#### Scenario: 无数据

- **WHEN** 当前筛选没有会话
- **THEN** 提示没有可导出的内容

#### Scenario: 防重复

- **WHEN** 导出正在进行
- **THEN** 重复点击不会启动新的导出

#### Scenario: 字段转义

- **WHEN** 用户名或频道名包含逗号、双引号或换行
- **THEN** CSV 字段按规则转义，不破坏列结构

### Requirement: Deafen 真实静音与同步

系统 SHALL 让 Deafen 真正静音所有远端音频并向服务端同步状态。

#### Scenario: 开启 Deafen

- **WHEN** 用户在语音房间或通话中关闭耳机（Deafen）
- **THEN** 所有已订阅远端音频轨道停止播放，之后新订阅的远端音频保持禁用

#### Scenario: 关闭 Deafen

- **WHEN** 用户重新开启耳机
- **THEN** 未被逐用户本地静音的远端音频恢复播放，本地静音的参与者保持静音

#### Scenario: Deafen 期间切换本地静音

- **WHEN** Deafen 开启时用户静音或取消静音某个参与者
- **THEN** 本地静音集合更新但不会漏出声音；Deafen 关闭后按最新集合恢复

#### Scenario: 引擎启动与重连

- **WHEN** 语音引擎在已保存 Deafen 偏好的情况下启动或重连
- **THEN** 初始远端音频即按 Deafen 状态禁用，无需用户再次点击

#### Scenario: 语音频道同步

- **WHEN** 客户端通过 `PUT /voice/{room}/me` 上报 `deaf`
- **THEN** 服务器保存并在参与者列表、实时更新与后续查询中返回 `deaf`

#### Scenario: 群组与私信通话同步

- **WHEN** 私信通话或群组通话参与者在 Deafen 状态变化后上报
- **THEN** 对应通话参与者接口返回最新 `deaf` 状态

#### Scenario: 参与者显示

- **WHEN** 语音房间或群组通话参与者已 Deafen
- **THEN** 参与者行显示耳机关闭图标；本人行反映本端 Deafen 状态

#### Scenario: 离线回退

- **WHEN** 离线模式下切换 Deafen
- **THEN** 本地偏好与图标立即更新，网络恢复后同步服务端

### Requirement: 语音治理权限与服务器 Deafen

系统 SHALL 提供独立的静音成员与 Deafen 成员权限，并支持管理员对语音参与者执行服务器 Deafen。

#### Scenario: 独立权限

- **WHEN** 角色被授予 `MUTE_MEMBERS` 或 `DEAFEN_MEMBERS` 而未授予 `MANAGE_CHANNELS`
- **THEN** 该成员可分别执行对应的语音治理动作，仍不能移出参与者

#### Scenario: 旧权限兼容

- **WHEN** 管理员只有 `MANAGE_CHANNELS` 而没有新增权限
- **THEN** 仍可静音、关闭摄像头/共享、Deafen 与移出语音参与者

#### Scenario: 权限接口

- **WHEN** 客户端请求 `/channels/{id}/voice/permissions`
- **THEN** 返回有效的 `manage_channels`、`mute_members`、`deafen_members`

#### Scenario: 服务器 Deafen

- **WHEN** 管理员对参与者执行 `deafen`
- **THEN** 服务器把 `server_deaf` 设为 true 并广播；目标客户端强制静音全部远端声音且无法自行解除

#### Scenario: 解除服务器 Deafen

- **WHEN** 管理员执行 `undeafen`
- **THEN** 服务器把 `server_deaf` 设为 false 并广播；目标客户端恢复本地 Deafen 偏好对应的播放状态

#### Scenario: 本人状态上报

- **WHEN** 被服务器 Deafen 的成员通过 `PUT /voice/{room}/me` 上报 `deaf`
- **THEN** 仅更新本地 `deaf`，不会清除 `server_deaf`

#### Scenario: 权限按钮

- **WHEN** 客户端语音房间展示参与者列表
- **THEN** 只有具备对应有效权限的成员看到静音/关闭画面/Deafen/移出按钮与服务器 Deafen 状态

### Requirement: 移动语音成员

系统 SHALL 支持管理员把语音成员移动到同服务器的另一个语音或 Stage 频道，并让被移动客户端自动切换。

#### Scenario: 权限校验

- **WHEN** 成员拥有 `MOVE_MEMBERS` 或 `MANAGE_CHANNELS` 并提交 `action=move`
- **THEN** 移动请求被接受并写入审计日志

#### Scenario: 移出与移动权限

- **WHEN** 无 `MOVE_MEMBERS` 且无 `MANAGE_CHANNELS` 的成员执行 `move` 或 `remove`
- **THEN** 返回 403

#### Scenario: 目标校验

- **WHEN** 提供不存在的、异服务器的、非语音/Stage 的或与当前相同的频道
- **THEN** 返回 400 或 404，且不修改参与者

#### Scenario: 房间投影与广播

- **WHEN** 移动成功
- **THEN** 旧房间不再包含该成员，并广播 `VOICE_STATE_UPDATE`，`moderated` 包含 `action=move` 与 `target_channel_id`

#### Scenario: 客户端自动切换

- **WHEN** 被移动成员收到包含自己的 `move` 广播
- **THEN** 客户端自动切换到目标频道并重新加入语音房间

#### Scenario: 离线本地音板

- **WHEN** 离线演示参与者没有服务端 user_id
- **THEN** 不显示移动操作

### Requirement: 服务器静音强制状态

系统 SHALL 区分本地静音与管理员服务器静音，并强制服务器静音直到管理员解除。

#### Scenario: 管理员静音

- **WHEN** 有权限管理员执行 `action=mute`
- **THEN** 参与者 `server_muted=true` 且 `mic=false`，并广播最新参与者列表

#### Scenario: 管理员解除静音

- **WHEN** 有权限管理员执行 `action=unmute`
- **THEN** `server_muted=false`、`mic=true`，并广播最新参与者列表

#### Scenario: 本人不能自行解除

- **WHEN** 被服务器静音的成员通过 `PUT /voice/{room}/me` 上报 `mic=true` 或点击麦克风按钮
- **THEN** 服务端/客户端均保持强制静音，并提示需管理员解除

#### Scenario: 管理员解除后恢复本地偏好

- **WHEN** 管理员解除服务器静音
- **THEN** 客户端恢复本人本地麦克风偏好并同步服务端

#### Scenario: 本地静音与服务器静音正交

- **WHEN** 成员在服务器静音前本地已静音
- **THEN** 管理员解除服务器静音后仍保持本地静音

#### Scenario: 状态展示

- **WHEN** 参与者被服务器静音
- **THEN** 语音房间参与者行显示「服务器静音」，本人麦克风控件显示关闭状态

### Requirement: 语音频道人数上限

服务端 SHALL 支持语音/Stage 频道设置 0–99 的人数上限并在加入时校验。

#### Scenario: 设置与清空

- **WHEN** 管理员 PATCH 语音或 Stage 频道的 `user_limit`（0–99）
- **THEN** 保存并返回新的 `user_limit`；0 表示不限制

#### Scenario: 非语音频道拒绝

- **WHEN** 对文字/论坛频道设置非零 `user_limit`，或创建时对非语音频道传入非零上限
- **THEN** 返回 400

#### Scenario: 超出范围

- **WHEN** `user_limit` 小于 0 或大于 99
- **THEN** 返回 422

#### Scenario: 满员拒绝

- **WHEN** 房间当前参与人数达到上限且新用户请求加入
- **THEN** 返回 409 `CONFLICT`，不创建参与者记录

#### Scenario: 重连不占新名额

- **WHEN** 已在房间内的成员再次请求加入以刷新 token
- **THEN** 即使房间已满也成功返回

#### Scenario: 离开后释放名额

- **WHEN** 已满房间中的成员离开
- **THEN** 其他成员可以加入

### Requirement: 语音频道状态

服务端 SHALL 支持语音/Stage 频道设置和清空状态文本，并按权限校验、写入审计日志与广播。

#### Scenario: 设置状态

- **WHEN** 有 `SET_VOICE_CHANNEL_STATUS` 或 `MANAGE_CHANNELS` 权限的成员 PATCH 语音频道 `status`
- **THEN** 去除首尾空白后保存（≤100 字）、写入审计并广播 `CHANNEL_UPDATE`

#### Scenario: 清空状态

- **WHEN** 提交空字符串或纯空白
- **THEN** `voice_status` 清空并广播

#### Scenario: 非语音频道

- **WHEN** 对文字/论坛频道调用语音频道状态接口
- **THEN** 返回 404

#### Scenario: 无权限

- **WHEN** 成员既无 `SET_VOICE_CHANNEL_STATUS` 也无 `MANAGE_CHANNELS`
- **THEN** 返回 403，不修改状态

#### Scenario: 长度限制

- **WHEN** 状态超过 100 个字符
- **THEN** 返回 422

#### Scenario: 频道树返回

- **WHEN** 客户端读取服务器频道树
- **THEN** 每个频道返回 `voice_status` 字段（非语音频道为空串）

### Requirement: Stage 发言权限与主持管理

系统 SHALL 通过 `REQUEST_TO_SPEAK` 控制上麦申请，并允许 Stage 主持人管理发言席位。

#### Scenario: 默认允许申请

- **WHEN** 普通听众未配置额外权限
- **THEN** 因 `REQUEST_TO_SPEAK` 在基线中，仍可提交上麦申请

#### Scenario: 权限拒绝

- **WHEN** 角色或频道覆盖拒绝 `REQUEST_TO_SPEAK`
- **THEN** 该成员申请上麦返回 403

#### Scenario: 已在发言席位

- **WHEN** 已是发言者的成员再次申请
- **THEN** 幂等返回 204

#### Scenario: 主持人调整席位

- **WHEN** Stage 发起人对听众/申请人调用席位接口
- **THEN** 可邀请为发言者（解除静音）或降为听众/拒绝（重新静音）

#### Scenario: 管理员调整

- **WHEN** 拥有 `MANAGE_CHANNELS` 的非发起人调整席位
- **THEN** 操作同样成功

#### Scenario: 客户端主持按钮

- **WHEN** Stage 发起人查看 Stage 页面
- **THEN** 听众显示「邀请发言」，其他发言人显示「降为听众」，上麦申请显示「允许发言」与「拒绝」

#### Scenario: 操作失败提示

- **WHEN** 申请或调整席位请求失败
- **THEN** 页面显示服务端错误并刷新 Stage 状态

### Requirement: 语音治理角色层级

系统 SHALL 在语音治理动作中校验操作者与目标成员的角色层级。

#### Scenario: 低角色不能操作高角色

- **WHEN** 非所有者操作者拥有语音治理权限，但最高角色位置不高于目标成员
- **THEN** `PATCH /voice/{room}/participants/{identity}` 返回 403，不修改目标状态

#### Scenario: 所有者可管理

- **WHEN** 服务器所有者对任意成员执行语音治理动作
- **THEN** 层级校验通过

#### Scenario: 操作自己

- **WHEN** 操作者对自己执行语音治理动作
- **THEN** 不因层级校验被拒绝

#### Scenario: 管理无角色成员

- **WHEN** 操作者拥有角色且目标成员没有显式角色
- **THEN** 层级校验通过（仍需对应权限位）

#### Scenario: 全部动作生效

- **WHEN** 层级校验失败
- **THEN** 静音、Deafen、关闭摄像头/共享、移出与移动均被拒绝

### Requirement: 语音播放音量与音板静音

客户端 SHALL 让输出音量影响语音消息播放，并提供音板独立音量与本机静音。

#### Scenario: 语音消息播放音量

- **WHEN** 输出音量为 0–100 时开始/恢复/变速/拖动播放语音消息
- **THEN** 播放进程使用对应音量参数

#### Scenario: 音板音量

- **WHEN** 本端或远端触发音板播放
- **THEN** 实际音量为 `output_volume × soundboard_volume / 100`（未静音时）

#### Scenario: 音板静音

- **WHEN** 用户开启本机音板静音
- **THEN** 新触发的本端/远端音板播放音量为 0，不影响其他声音

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 音板静音与音板音量保持上次设置

#### Scenario: 快捷控制

- **WHEN** 语音房间音板面板展开
- **THEN** 提供静音切换与 ±5 音量调整，并更新显示

### Requirement: 音板播放权限

系统 SHALL 通过 `USE_SOUNDBOARD` 限制音板播放，并在服务端校验后才能播放。

#### Scenario: 默认允许

- **WHEN** 普通成员未额外配置权限
- **THEN** 因 `USE_SOUNDBOARD` 在基线中，可调用播放校验接口

#### Scenario: 权限拒绝

- **WHEN** 角色或频道覆盖拒绝 `USE_SOUNDBOARD`
- **THEN** 播放校验接口返回 403，客户端提示且不播放

#### Scenario: 非语音频道

- **WHEN** 在文字/论坛频道调用音板播放校验
- **THEN** 返回 404

#### Scenario: 音效不存在或异服

- **WHEN** 音效不存在或不属于当前服务器
- **THEN** 返回 404

#### Scenario: 权限接口

- **WHEN** 客户端读取 `/channels/{id}/voice/permissions`
- **THEN** 返回 `use_soundboard` 布尔值

#### Scenario: 客户端入口

- **WHEN** 当前成员无 `USE_SOUNDBOARD`
- **THEN** 语音房间隐藏音板入口，且直接调用播放客户端逻辑被服务端拒绝

### Requirement: 语音设备偏好持久化

客户端 SHALL 持久化用户选择的音频输入/输出设备，并在下次启动语音时自动应用。

#### Scenario: 保存与重启恢复

- **WHEN** 用户切换麦克风或扬声器设备后重启客户端
- **THEN** 偏好保留设备 ID 与名称，设置页显示上次选择的名称

#### Scenario: 启动自动下发

- **WHEN** 已保存设备的语音引擎启动
- **THEN** 启动后自动下发对应的录音与播放设备

#### Scenario: 设备失效回退

- **WHEN** 已保存设备在本次系统设备列表中不存在
- **THEN** 自动回退到首个可用设备并下发切换

#### Scenario: 旧配置兼容

- **WHEN** 偏好文件没有设备字段
- **THEN** 按系统默认设备处理，不报错

### Requirement: 输入音量与本地预览音量

客户端 SHALL 将输入音量应用于语音消息录制，并将输出音量应用于麦克风测试与语音消息预览回放。

#### Scenario: 语音消息录制输入音量

- **WHEN** 用户以 0–100 的输入音量录制并发送语音消息
- **THEN** 录制的 ffmpeg 滤镜或原生 WAV 转 Ogg 过程按输入音量增益输出

#### Scenario: 原生与回退一致

- **WHEN** 使用原生 WAV 采集或 ffmpeg 采集
- **THEN** 两种路径都会应用输入音量，默认 100% 不改变电平

#### Scenario: 本地预览回放音量

- **WHEN** 播放麦克风测试回放或语音消息发送前预览
- **THEN** 使用当前输出音量播放

#### Scenario: 旧偏好兼容

- **WHEN** 偏好未包含音量字段
- **THEN** 默认输入 80%、输出 100%

### Requirement: 输入灵敏度与语音活动检测

客户端 SHALL 提供可持久化的输入灵敏度，并按灵敏度门限判定麦克风电平与语音消息录音是否检测到语音。

#### Scenario: 灵敏度持久化

- **WHEN** 用户在设置页调整输入灵敏度后重启客户端
- **THEN** 设置保留上次选择的百分比，旧偏好文件缺省为 50%

#### Scenario: 门限映射

- **WHEN** 灵敏度为 0、50 或 100
- **THEN** 对应门限分别为 35、19、3，电平大于等于门限时判定为检测到语音

#### Scenario: 麦克风测试提示

- **WHEN** 麦克风测试实时电平达到或低于当前灵敏度门限
- **THEN** 电平条按门限着色并显示「检测到语音」或「环境安静」及门限数值

#### Scenario: 语音消息录音未检测到语音

- **WHEN** 录音过程中没有任何电平达到灵敏度门限
- **THEN** 预览区显示「未检测到语音」提示，录音完成提示引导提高输入灵敏度

#### Scenario: 语音消息录音检测到语音

- **WHEN** 录音过程中有电平达到灵敏度门限
- **THEN** 预览区不显示未检测到语音提示

### Requirement: 按键说话按键可配置

客户端 SHALL 允许用户选择按键说话使用的按键并持久化，旧配置缺省为 V 键。

#### Scenario: 可选按键与循环切换

- **WHEN** 用户点击「按键说话按键」切换按钮
- **THEN** 按键在 V → B → N → T → V 之间循环，设置页立即显示新按键

#### Scenario: 按下与松开响应

- **WHEN** 开启按键说话并在语音频道中按住当前配置按键（不区分大小写）
- **THEN** 临时开麦并进入按键说话状态；松开该按键后闭麦并退出状态，其他字母键不触发

#### Scenario: 持久化与旧配置兼容

- **WHEN** 用户选择新按键后重启客户端，或偏好中没有该字段
- **THEN** 分别恢复上次选择的按键，缺省使用 V；非法值回退为 V

#### Scenario: 重置设置

- **WHEN** 用户恢复默认设置
- **THEN** 按键说话按键恢复为 V

### Requirement: 语音频道快捷邀请好友

客户端 SHALL 允许用户在语音房间面板中直接向好友发送当前语音频道的邀请私信。

#### Scenario: 打开邀请面板

- **WHEN** 用户点击语音房间底栏的「邀请好友」
- **THEN** 面板展开并列出最多 8 位好友（在线优先）及在线/离线状态与发送中/结果提示

#### Scenario: 发送邀请

- **WHEN** 用户在线点击某位好友的「发送邀请」
- **THEN** 客户端在当前语音频道创建 1 小时单次邀请，解析或创建与好友的私信会话，并发送包含语音频道名与 `discord.gg/{code}` 的私信

#### Scenario: 防重复与状态提示

- **WHEN** 邀请正在发送时再次点击，或发送成功/失败
- **THEN** 发送中忽略重复点击；成功提示已向好友发送语音频道邀请，失败提示原因并保留面板

#### Scenario: 离线或缺少会话

- **WHEN** 离线模式点击邀请，或找不到好友私信与用户 ID
- **THEN** 不发送请求并显示对应提示

#### Scenario: 离开语音清理

- **WHEN** 用户离开语音频道或重置会话
- **THEN** 邀请面板关闭并清空发送中与提示状态

### Requirement: 按键说话松手延迟

客户端 SHALL 允许用户配置按键说话松手后的延迟闭麦时间并持久化。

#### Scenario: 延迟档位

- **WHEN** 用户点击「松手延迟」切换按钮
- **THEN** 延迟在 0 → 200 → 500 → 1000 → 0 ms 之间循环显示；默认 0 ms，非法偏好值吸附到最近档位

#### Scenario: 延迟闭麦

- **WHEN** 按键说话松开按键且延迟大于 0
- **THEN** 麦克风在延迟到期后才关闭，期间其他按键不影响；延迟为 0 时立即关闭

#### Scenario: 延迟期间重新按住

- **WHEN** 松手延迟期间用户再次按住按键说话键
- **THEN** 取消旧的延迟闭麦并保持开麦，旧计时器到点后不得闭麦

#### Scenario: 取消延迟闭麦

- **WHEN** 延迟期间切换按键、关闭按键说话、离开语音或重置会话
- **THEN** 取消待执行的闭麦任务并确保麦克风关闭

### Requirement: 语音邀请面板好友搜索

客户端 SHALL 在语音房间邀请面板提供按名称搜索好友的过滤能力。

#### Scenario: 输入关键字过滤

- **WHEN** 用户在邀请面板搜索框输入关键字
- **THEN** 面板实时只显示名称包含该关键字（不区分大小写）的好友，在线优先排序后最多显示 8 位

#### Scenario: 搜索无结果

- **WHEN** 关键字没有匹配任何好友
- **THEN** 面板显示「没有匹配的好友」；没有任何好友时显示「暂无好友可邀请」

#### Scenario: 切换面板清空搜索

- **WHEN** 用户关闭或重新打开邀请面板
- **THEN** 搜索框内容被清空，恢复显示完整好友列表

### Requirement: 语音邀请最近记录

客户端 SHALL 记录最近成功发送语音邀请的好友并在邀请面板提供快捷再次邀请。

#### Scenario: 记录最近邀请

- **WHEN** 语音频道邀请成功发送给某位好友
- **THEN** 该好友被移动到「最近邀请」首位，同名去重且最多保留 8 位，并随偏好持久化

#### Scenario: 快捷再次邀请

- **WHEN** 邀请面板中存在最近邀请记录
- **THEN** 搜索框下方显示最多 5 位「最近邀请」快捷项，点击即可再次向该好友发送当前语音频道邀请

#### Scenario: 持久化与重置

- **WHEN** 重启客户端或恢复默认设置
- **THEN** 重启后恢复最近邀请记录；演示重置时清空记录，离开语音频道保留记录

### Requirement: 按键说话按键录制监听

客户端 SHALL 支持通过监听录制为按键说话选择任意单个字母或数字键。

#### Scenario: 进入监听并按键

- **WHEN** 用户在设置页点击「按键说话按键」后按下单个字母或数字键（不区分大小写）
- **THEN** 客户端退出监听并把该键保存为按键说话按键（归一化为小写），设置页显示新按键

#### Scenario: 取消监听

- **WHEN** 监听期间按 Esc、再次点击按键行或关闭设置页
- **THEN** 退出监听并保留原按键，不修改偏好

#### Scenario: 监听吞键

- **WHEN** 处于监听状态时按下非 Esc 的其他按键（含快捷键）
- **THEN** 不触发快捷键或其他操作，仅合法单字符键会被记录

#### Scenario: 旧偏好与非法值

- **WHEN** 偏好中保存 V/B/N/T 旧值或任意非法字符串
- **THEN** 合法单字符键原样保留（小写），非法值回退为 V；预设循环从自定义键回到 V

### Requirement: 语音邀请排除已在频道好友

客户端 SHALL 识别已在当前语音频道的好友，并在邀请面板提示且阻止重复邀请。

#### Scenario: 已在频道显示

- **WHEN** 邀请面板中的好友已是当前语音频道参与者
- **THEN** 该好友行显示「已在频道」且不显示「发送邀请」入口

#### Scenario: 阻止重复邀请

- **WHEN** 点击已在当前语音频道的好友或最近邀请快捷项
- **THEN** 不创建邀请也不发送私信，提示「该好友已在当前语音频道」

#### Scenario: 未连接或不在频道

- **WHEN** 好友不在当前语音频道
- **THEN** 按原有流程显示「发送邀请」并允许发送

### Requirement: 按键说话修饰键组合

客户端 SHALL 支持为按键说话录制带 Ctrl/Alt/Shift/Cmd 修饰键的单键组合并精确匹配。

#### Scenario: 录制组合键

- **WHEN** 用户在按键监听状态按下带修饰键的字母或数字键（例如 Ctrl+Shift+V 或 Cmd+Alt+7）
- **THEN** 客户端保存规范顺序的组合绑定，并在设置页显示如 `Ctrl + Shift + V` 的标签

#### Scenario: 精确匹配按下

- **WHEN** 按键说话绑定为组合键
- **THEN** 只有按下主键且修饰键状态与绑定完全一致时才临时开麦；缺少或多余修饰键不触发

#### Scenario: 松开主键

- **WHEN** 组合键按键说话处于激活状态且松开主键（即使修饰键先松开）
- **THEN** 根据主键松开事件进入闭麦或松手延迟流程

#### Scenario: 旧单键与非法偏好兼容

- **WHEN** 偏好中保存旧单键 V/X，或保存非法字符串
- **THEN** 旧单键规范化为无修饰单键（小写），非法值回退为 `v`

### Requirement: 语音邀请发送状态展示

客户端 SHALL 在当前语音会话中记录已成功邀请的好友，并在邀请面板好友行展示发送状态。

#### Scenario: 发送成功标记

- **WHEN** 语音频道邀请成功发送给某位好友
- **THEN** 该好友行状态显示「已邀请」并使用成功色；仍可再次点击发送邀请

#### Scenario: 状态优先级

- **WHEN** 好友同时满足多个状态
- **THEN** 显示优先级为「已在频道」高于「正在发送邀请…」，高于「已邀请」，高于「发送邀请」

#### Scenario: 清理时机

- **WHEN** 用户离开语音频道、切换到其他语音频道或重置会话
- **THEN** 清空已邀请标记并恢复「发送邀请」；最近邀请快捷项仍保留

### Requirement: 一键邀请全部在线好友

客户端 SHALL 允许在语音邀请面板一键向所有在线、未在当前频道且本次会话尚未邀请的好友发送当前语音频道邀请。

#### Scenario: 可邀请数量

- **WHEN** 邀请面板打开
- **THEN** 显示「邀请全部在线 (N)」，N 为在线且未在频道且尚未邀请的好友数量；N 为 0 时点击提示「没有可邀请的在线好友」

#### Scenario: 批量发送成功

- **WHEN** 用户点击「邀请全部在线」且在线已连接语音频道
- **THEN** 客户端创建一条单次配额等于目标人数的 1 小时邀请，为每个目标解析或创建私信并发送相同邀请文案，成功后标记已邀请并记录最近邀请

#### Scenario: 发送中防重复

- **WHEN** 批量邀请正在发送
- **THEN** 按钮显示发送中状态，再次点击不会重复创建邀请或发送私信

#### Scenario: 部分失败与离线

- **WHEN** 部分好友私信发送失败，或离线/未连接频道
- **THEN** 成功的好友仍被标记并显示成功/失败数量汇总；离线或未连接时不发请求并显示对应提示

### Requirement: 音板面板音效搜索

客户端 SHALL 在语音房间音板面板提供按名称搜索音效的过滤能力。

#### Scenario: 输入关键字过滤

- **WHEN** 用户在音板搜索框输入关键字
- **THEN** 面板只显示名称包含该关键字（不区分大小写、忽略前后空格）的音效，播放时仍对应原音效

#### Scenario: 搜索无结果

- **WHEN** 关键字没有匹配任何音效且服务器存在音效
- **THEN** 面板显示「没有匹配的音效」；服务器没有任何音效时显示原有上传提示

### Requirement: 音板收藏与最近播放

客户端 SHALL 允许收藏服务器音效并记录最近播放的音效，在音板面板提供快捷播放区。

#### Scenario: 收藏切换

- **WHEN** 用户点击音效的 ☆/★ 按钮
- **THEN** 该音效 ID 在收藏列表中添加或移除，偏好持久化，按钮图标与「收藏」快捷区同步更新

#### Scenario: 最近播放

- **WHEN** 音效播放成功启动（在线校验通过或离线演示播放）
- **THEN** 该音效记录到最近播放首位，同名音效 ID 去重且最多保留 5 个，持久化保存

#### Scenario: 快捷区过滤与播放

- **WHEN** 音板搜索框有关键字或点击收藏/最近播放区域中的音效
- **THEN** 快捷区域按同一搜索词过滤，点击快捷项播放对应的原音效并更新最近播放

#### Scenario: 偏好兼容

- **WHEN** 偏好文件没有收藏或最近播放字段
- **THEN** 默认均为空列表，不影响音板正常使用

### Requirement: 音板仅看收藏筛选

客户端 SHALL 在音板面板提供「仅看收藏」筛选开关。

#### Scenario: 开启仅看收藏

- **WHEN** 用户点击「仅看收藏」且已收藏部分音效
- **THEN** 主音效网格与「最近播放」只显示已收藏音效，「收藏」快捷区隐藏

#### Scenario: 无收藏提示

- **WHEN** 开启仅看收藏但尚未收藏任何音效
- **THEN** 音效网格区域显示「暂无收藏音效，点击 ☆ 收藏」

#### Scenario: 与搜索组合

- **WHEN** 仅看收藏开启且输入搜索词
- **THEN** 仅显示名称匹配搜索词的已收藏音效；无匹配显示「没有匹配的音效」，关闭仅看收藏后恢复全部音效

### Requirement: 语音邀请仅看在线筛选

客户端 SHALL 在语音邀请面板提供「仅看在线」筛选开关。

#### Scenario: 开启仅看在线

- **WHEN** 用户点击「仅看在线」
- **THEN** 好友列表与「最近邀请」快捷项只显示当前在线的好友，隐藏离线好友

#### Scenario: 与搜索组合与空态

- **WHEN** 仅看在线开启且输入搜索词，或没有任何在线好友
- **THEN** 仅显示同时匹配搜索词的在线好友；有搜索词无匹配显示「没有匹配的好友」，无在线好友且无搜索词显示「暂无在线好友」

#### Scenario: 关闭筛选

- **WHEN** 用户再次点击「仅看在线」
- **THEN** 恢复显示全部好友与最近邀请记录

### Requirement: 语音邀请汇总与最近记录清空

客户端 SHALL 在语音邀请面板展示本次会话已邀请人数，并允许清空最近邀请记录。

#### Scenario: 已邀请汇总

- **WHEN** 本次语音会话已有成功邀请的好友
- **THEN** 邀请面板标题旁显示「已邀请 N 位」（英文界面 `Invited N`）；无已邀请时不显示

#### Scenario: 清空最近邀请

- **WHEN** 用户点击「最近邀请」旁的「清空最近」
- **THEN** 最近邀请列表与持久化记录清空，本次会话已邀请状态保持不变

### Requirement: 通话记录结果筛选

客户端 SHALL 允许在通话记录面板按通话结果筛选记录，并与时间范围、搜索组合生效。

#### Scenario: 选择结果

- **WHEN** 用户点击已接通/未接来电/已拒绝/已取消筛选项
- **THEN** 列表只显示对应结果的通话记录；点击全部恢复全部结果

#### Scenario: 组合与导出

- **WHEN** 结果筛选与时间范围、搜索词同时生效后导出 CSV
- **THEN** 导出内容只包含过滤后的记录；无匹配时按空列表处理

#### Scenario: 英文标签

- **WHEN** 英文界面查看结果筛选项
- **THEN** 显示 All / Connected / Missed / Declined / Cancelled

### Requirement: 历史记录清空二次确认

客户端 SHALL 在清空通话记录和语音频道记录前要求用户二次确认。

#### Scenario: 首次点击清空

- **WHEN** 用户点击通话记录或语音记录面板的「清空」
- **THEN** 不立即删除记录，改为显示「确认清空」与「取消」

#### Scenario: 确认与取消

- **WHEN** 用户点击「确认清空」，或点击「取消」
- **THEN** 确认后执行原有清空逻辑并退出确认态；取消只退出确认态，记录保持不变

#### Scenario: 面板切换复位

- **WHEN** 用户关闭/重新打开对应历史面板或重置会话
- **THEN** 未确认的清空操作被取消，确认态复位

### Requirement: 语音记录排序

客户端 SHALL 允许在语音记录面板按加入时间或停留时长排序。

#### Scenario: 最新在前

- **WHEN** 用户选择「最新在前」
- **THEN** 记录按加入时间从新到旧排列

#### Scenario: 停留最长

- **WHEN** 用户选择「停留最长」
- **THEN** 记录按停留秒数从大到小排列，相同停留时长按加入时间从新到旧排列

#### Scenario: 组合与导出

- **WHEN** 与范围、频道、搜索组合后导出 CSV
- **THEN** 导出顺序与当前排序和过滤结果一致

### Requirement: 通话记录排序

客户端 SHALL 允许在通话记录面板按发起时间或通话时长排序。

#### Scenario: 最新在前

- **WHEN** 用户选择「最新在前」
- **THEN** 记录按发起时间从新到旧排列

#### Scenario: 最长通话

- **WHEN** 用户选择「最长通话」
- **THEN** 记录按通话时长秒数从大到小排列，时长相同按发起时间从新到旧排列

#### Scenario: 组合与导出

- **WHEN** 与时间范围、结果筛选、搜索组合后导出 CSV
- **THEN** 导出顺序与内容与当前过滤排序结果一致

### Requirement: 设置页管理本地静音成员

客户端 SHALL 在设置页展示已本地静音的成员并允许逐条或全部解除。

#### Scenario: 查看本地静音成员

- **WHEN** 用户打开设置「声音与视频」且存在本地静音成员
- **THEN** 「本地静音的成员」分区按名称排序列出成员，并提供逐条「取消静音」与「全部取消本地静音」

#### Scenario: 逐条解除

- **WHEN** 用户点击某成员「取消静音」
- **THEN** 从持久化集合移除该成员；若当前已连接语音，立即对其远端轨道解除本地静音

#### Scenario: 全部解除与空态

- **WHEN** 用户点击「全部取消本地静音」或没有任何本地静音成员
- **THEN** 全部解除并同步下发；空集合时显示「没有本地静音的成员」

### Requirement: 音板收藏清空

客户端 SHALL 在音板面板提供一键清空全部已收藏音效的操作。

#### Scenario: 清空收藏

- **WHEN** 用户在「收藏」快捷区点击「清空收藏」
- **THEN** 收藏列表被清空并持久化，收藏区隐藏且「仅看收藏」筛选自动关闭，恢复显示全部音效

#### Scenario: 再次收藏

- **WHEN** 清空后用户点击任意音效的 ☆
- **THEN** 该音效重新加入收藏，收藏区与仅看收藏筛选可正常使用

### Requirement: 音板最近播放清空

客户端 SHALL 在音板面板提供清空最近播放记录的操作。

#### Scenario: 清空最近播放

- **WHEN** 用户在「最近播放」快捷区点击「清空」
- **THEN** 最近播放记录被清空并持久化，快捷区隐藏；再次播放音效后重新记录

### Requirement: 语音房间参与者搜索

客户端 SHALL 在语音房间面板提供按名称搜索参与者的过滤入口。

#### Scenario: 过滤参与者

- **WHEN** 用户输入关键字
- **THEN** 只显示名称包含关键字（不区分大小写）的参与者，包含本人的匹配规则同样生效

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配任何参与者
- **THEN** 面板显示「没有匹配的参与者」

#### Scenario: 清空搜索

- **WHEN** 搜索框清空
- **THEN** 恢复显示本人与全部参与者

### Requirement: 语音邀请附言

客户端 SHALL 允许用户在语音邀请面板填写可选附言，并随单人及批量邀请私信一起发送。

#### Scenario: 带附言发送

- **WHEN** 用户填写附言（如“开黑缺一”）并邀请好友或一键邀请全部在线
- **THEN** 邀请私信正文在频道与邀请码文案后换行追加该附言，附言首尾空白被去除且最多 200 字

#### Scenario: 空附言

- **WHEN** 附言为空或仅空白
- **THEN** 私信正文与未填写附言时一致，不追加空行

### Requirement: 最近邀请单条移除

客户端 SHALL 允许在语音邀请面板逐条移除最近邀请记录。

#### Scenario: 移除单条

- **WHEN** 用户点击某条最近邀请右侧的 ×
- **THEN** 只移除该好友的最近邀请记录并持久化，不触发邀请请求，其余最近邀请与本次会话已邀请状态保持不变

### Requirement: 音板收藏与最近播放单条移除

客户端 SHALL 允许在语音音板面板逐条移除收藏与最近播放记录。

#### Scenario: 移除单条收藏

- **WHEN** 用户点击某个收藏音效右侧的 ×
- **THEN** 只移除该音效的收藏记录并持久化，不触发播放，其余收藏与音效网格保持不变

#### Scenario: 移除单条最近播放

- **WHEN** 用户点击某个最近播放音效右侧的 ×
- **THEN** 只移除该音效的最近播放记录并持久化，不触发播放，其余最近播放保持不变

### Requirement: 语音与通话历史单条移除

客户端 SHALL 允许在语音记录与通话记录面板逐条移除本地历史记录。

#### Scenario: 移除语音记录

- **WHEN** 用户点击某条语音频道会话记录右侧的删除按钮
- **THEN** 只移除该条本地记录并持久化，其余记录与当前进行中会话展示保持不变

#### Scenario: 移除通话记录

- **WHEN** 用户点击某条通话记录右侧的删除按钮
- **THEN** 只移除该条本地记录并持久化，不发起通话或打开群组，其余记录保持不变

### Requirement: 本地静音成员搜索

客户端 SHALL 在设置页「本地静音的成员」分区提供按成员名称搜索的过滤入口。

#### Scenario: 过滤本地静音成员

- **WHEN** 用户在搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的本地静音成员，取消静音仍作用于对应成员

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的本地静音成员
- **THEN** 显示「没有匹配的已静音成员。」；清空关键字后恢复显示全部本地静音成员

### Requirement: 语音管理列表搜索

客户端 SHALL 在语音管理面板提供按发送者或标签搜索语音消息的过滤入口。

#### Scenario: 过滤语音消息

- **WHEN** 用户在语音管理搜索框输入关键字
- **THEN** 只显示发送者或标签包含该关键字（不区分大小写、忽略首尾空白）的语音消息，勾选与批量操作仍作用于对应消息

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的语音消息
- **THEN** 显示「没有匹配的语音消息。」；清空关键字后恢复显示全部语音消息
