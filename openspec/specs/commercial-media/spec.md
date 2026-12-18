# commercial-media Specification

## Purpose

打通真实附件链路：客户端选择文件、后端接收与校验、对象存储保存、消息内可预览，并具备配额与清理能力。

## Requirements

### Requirement: 客户端真实上传

客户端 SHALL 选择本地文件并上传到后端，上传中 MUST 显示进度，失败 MUST 可重试。消息发送 MUST 引用已上传附件 id。

#### Scenario: 上传并发送

- **WHEN** 用户选择图片并发送
- **THEN** 附件上传成功，消息展示真实文件预览

#### Scenario: 上传失败重试

- **WHEN** 网络中断后点击重试
- **THEN** 不重复创建消息，附件只保留一份

### Requirement: 类型与大小校验

后端 SHALL 校验 MIME 与文件大小，拒绝超限或伪装类型。上限 MUST 可配置。

#### Scenario: 超过大小

- **WHEN** 上传超过配置上限
- **THEN** 返回 413，不保存文件

#### Scenario: 伪装类型

- **WHEN** 扩展名为图片但内容非图片
- **THEN** 后端拒绝并记录失败

### Requirement: 预览与缩略图

图片 SHALL 生成缩略图，视频 MUST 至少返回可播放 URL。消息内 MUST 展示文件名、大小与下载链接。

#### Scenario: 图片预览

- **WHEN** 消息包含图片附件
- **THEN** 客户端展示缩略图，点击打开原图

#### Scenario: 文件卡片

- **WHEN** 附件为普通文件
- **THEN** 展示类型、大小、下载按钮

### Requirement: 配额与清理

系统 SHALL 按用户或服务器限制附件总量，并定期清理未引用孤儿文件。

#### Scenario: 超过配额

- **WHEN** 用户存储超过配额
- **THEN** 拒绝新上传并提示可清理空间

#### Scenario: 孤儿清理

- **WHEN** 附件超过保留期且未挂到消息
- **THEN** 后台删除存储对象与元数据

### Requirement: 转发保留附件

频道消息转发到频道时，系统 SHALL 复制原消息的全部附件（含缩略图）到独立存储 key，并在转发消息
上创建新的附件记录；原消息或其附件后续变化 MUST NOT 影响已转发的副本。

#### Scenario: 转发带图消息

- **WHEN** 转发一条含 1 个 PNG 附件的频道消息到另一频道
- **THEN** 转发消息返回 `attachments` 含 1 项，`id` 与原附件不同、文件名相同，url 指向新文件

#### Scenario: 源附件缺失

- **WHEN** 原附件文件在存储中已不存在
- **THEN** 转发仍然成功，仅跳过该附件，正文与其它附件正常

#### Scenario: 原消息变化

- **WHEN** 原消息被删除或原附件被清理
- **THEN** 转发消息的附件仍可通过其 url 访问

#### Scenario: 多附件

- **WHEN** 原消息含多个附件
- **THEN** 全部复制并以相同顺序返回，`payload.forward_attachment_count` 等于复制数量

### Requirement: 转发保留投票语义

转发带投票的消息时，系统 SHALL 深拷贝题目、选项、多选与结束状态，MUST NOT 复制任何选票，
转发结果是零票的新投票。

#### Scenario: 转发投票

- **WHEN** 原投票已有 1 票并被转发
- **THEN** 转发消息的 `poll.total_votes=0`，选项顺序与文案一致，原投票仍为 1 票

#### Scenario: 结束状态

- **WHEN** 原投票已结束
- **THEN** 转发出的新投票同样为已结束，不能再投票

### Requirement: 转发保留贴纸/GIF

转发消息 SHALL 保留来源 `payload` 中的 `sticker` 与 `gif` 字段，使客户端继续渲染对应卡片。

#### Scenario: 贴纸消息

- **WHEN** 转发 `payload.sticker` 非空的频道消息
- **THEN** 转发消息的 payload 含相同 sticker，客户端显示贴纸卡

#### Scenario: 私信目标限制

- **WHEN** 转发带附件的消息到私信
- **THEN** 正文与贴纸/GIF 正常转发，附件不出现；该限制在文档中说明

### Requirement: 图片附件真实预览

客户端 SHALL 为图片附件加载真实内容并显示缩略图；加载中或失败时 MUST 显示占位图标，
不得阻塞消息正文与其他卡片。

#### Scenario: 图片附件

- **WHEN** 消息带 `image/*` 附件且 `thumbnail_url` 可访问
- **THEN** 卡片显示缩略图，点击仍可打开预览浮层

#### Scenario: 加载失败

- **WHEN** 缩略图返回 404 或解码失败
- **THEN** 卡片保留图标占位，消息其余内容正常显示

#### Scenario: 无缩略图

- **WHEN** 服务端只返回原图 `url`
- **THEN** 客户端使用原图作为预览

### Requirement: 多附件渲染

客户端 SHALL 渲染消息的全部附件；一条消息含多个附件时 MUST 依次展示，不能只显示第一个。

#### Scenario: 两个附件

- **WHEN** 消息 `attachments` 含 2 项
- **THEN** 界面显示 2 张附件卡，名称与大小分别对应

#### Scenario: 旧快照

- **WHEN** 本地快照只有单个 `attachment` 字段
- **THEN** 仍按单附件渲染，不报错

### Requirement: 发送端多附件

客户端 SHALL 允许一次选择多个文件并在一条消息中发送；每个文件 MUST 独立上传，
全部成功后以同一组附件 id 发送。

#### Scenario: 选择两个文件

- **WHEN** 用户通过文件对话框选中 2 个文件
- **THEN** 输入区出现 2 个附件条，发送后一条消息包含 2 个附件

#### Scenario: 单个文件失败

- **WHEN** 第 2 个文件上传失败
- **THEN** 消息标记为发送失败，不产生只有部分附件的消息，可整体重试

#### Scenario: 超过上限

- **WHEN** 用户一次选择超过 10 个文件
- **THEN** 只保留前 10 个并提示上限，其余忽略

#### Scenario: 重试

- **WHEN** 用户对失败的多附件消息点击重试
- **THEN** 全部附件重新上传后发送，附件顺序与选择顺序一致

### Requirement: 分片上传与进度

客户端 SHALL 以分片方式上传附件并展示真实字节进度；服务端 MUST 按 offset 追加、校验总大小后
才让附件可用。

#### Scenario: 分片上传

- **WHEN** 客户端把 3MB 文件按 256KB 分片提交
- **THEN** 每片成功后进度递增，complete 后附件可下载且大小一致

#### Scenario: 偏移错误

- **WHEN** offset 与服务端已接收字节不一致
- **THEN** 返回 400，不写入

#### Scenario: 未完成

- **WHEN** 分片未全部到达就请求下载
- **THEN** 返回 404

#### Scenario: 重置重试

- **WHEN** 重新从 offset=0 上传同一任务
- **THEN** 服务端截断旧分片并重新计数

### Requirement: 取消上传

用户 SHALL 能在上传过程中取消；客户端 MUST 停止发送并调用删除接口清理服务端分片。

#### Scenario: 取消

- **WHEN** 用户点击某个上传任务的「取消」
- **THEN** 网络线程在下一分片边界停止、删除分片，消息标记发送失败

#### Scenario: 已完成取消

- **WHEN** 对已完成的附件调用取消
- **THEN** 返回 409，不删除文件

#### Scenario: 进度面板

- **WHEN** 上传进行中
- **THEN** 输入区上方显示每个文件的进度条、百分比与取消按钮；结束后自动收起

### Requirement: 附件真实预览

附件预览弹层 SHALL 使用附件 URL 展示原图或文件信息；有 URL 时 MUST 支持打开与复制链接，
无 URL 的本地演示附件 MUST 明确提示而不是伪装下载。

#### Scenario: 图片附件

- **WHEN** 打开带 `url` 的图片附件
- **THEN** 弹层显示原图（等比、最大高度 320px），并提供「打开原文件」「复制链接」

#### Scenario: 文件附件

- **WHEN** 打开非图片附件
- **THEN** 显示文件图标与说明，可打开原文件或复制链接

#### Scenario: 本地演示附件

- **WHEN** 附件 URL 为空
- **THEN** 显示「没有可访问的文件地址」，按钮回退为复制文件名

#### Scenario: 加载中

- **WHEN** 图片尚未加载完成
- **THEN** 显示加载提示，完成后自动替换为图片

### Requirement: 附件保存到本地

附件预览 SHALL 支持把附件下载并保存到用户选择的位置；下载中 MUST 显示状态，失败 MUST 提示且可重试。

#### Scenario: 保存成功

- **WHEN** 用户在图片/文件预览中点击「保存到本地」并选择路径
- **THEN** 文件写入该路径，预览显示「已保存到 …」

#### Scenario: 下载失败

- **WHEN** 附件 URL 请求失败
- **THEN** 显示失败提示，预览保持打开，可再次点击

#### Scenario: 取消保存

- **WHEN** 下载完成后用户在保存对话框取消
- **THEN** 不写文件，不显示错误

#### Scenario: 本地演示附件

- **WHEN** 附件 URL 为空
- **THEN** 不显示保存按钮，并提示没有可下载地址

### Requirement: 语音消息

用户 SHALL 能录制、发送与播放语音消息；频道、群组与私信 MUST 支持语音消息类型与单音频附件。

#### Scenario: 录制发送

- **WHEN** 用户点击麦克风录制后再次点击停止
- **THEN** 上传音频并发送语音消息，列表显示时长卡片

#### Scenario: 频道/群组

- **WHEN** 发送带 `voice_duration_ms` 的单附件消息
- **THEN** 服务端返回 `type=voice` 与 `payload.duration_ms`

#### Scenario: 附件校验

- **WHEN** 语音消息附件数量不为 1
- **THEN** 返回 400，不创建消息

#### Scenario: 播放

- **WHEN** 用户点击语音卡片
- **THEN** 下载音频并本地播放

#### Scenario: 录音失败

- **WHEN** 麦克风权限缺失、没有声音或录音过短
- **THEN** 提示原因，不发送空消息

#### Scenario: 平台限制

- **WHEN** 非 macOS 用户点击录音
- **THEN** 提示当前平台不支持，不崩溃

#### Scenario: 持久化

- **WHEN** 客户端重启
- **THEN** 语音消息仍显示卡片与时长，可再次播放

### Requirement: 语音消息录制预览

客户端 SHALL 在录音时显示时长并允许取消；停止后 MUST 进入预览，用户确认后才发送；语音消息 SHOULD 携带波形。

#### Scenario: 录制计时

- **WHEN** 用户开始录音
- **THEN** 显示已录秒数，最长 5 分钟

#### Scenario: 取消录音

- **WHEN** 用户在录音中点击取消
- **THEN** 停止录音、删除临时文件，不发送

#### Scenario: 预览

- **WHEN** 用户停止录音
- **THEN** 显示时长、波形与试听/删除/发送按钮，不自动发送

#### Scenario: 删除预览

- **WHEN** 用户点击删除
- **THEN** 删除临时文件，退出预览

#### Scenario: 发送预览

- **WHEN** 用户点击发送
- **THEN** 上传并发送语音消息，列表显示波形卡片

#### Scenario: 波形持久化

- **WHEN** 语音消息发送成功
- **THEN** payload 包含 0–100 的波形段，重启后仍展示

#### Scenario: 旧消息兼容

- **WHEN** 语音消息没有波形
- **THEN** 卡片显示平直占位波形

### Requirement: 语音消息播放控制

语音消息卡片 SHALL 支持播放/停止切换与进度显示；同一时间 MUST 只播放一条。

#### Scenario: 播放

- **WHEN** 用户点击语音卡片
- **THEN** 下载并播放，图标变为停止，波形随进度着色

#### Scenario: 停止

- **WHEN** 播放中再次点击
- **THEN** 立即停止子进程并复位波形

#### Scenario: 切换消息

- **WHEN** 播放中点击另一条语音
- **THEN** 停止旧语音并从新语音开始

#### Scenario: 播放完成

- **WHEN** 达到消息时长
- **THEN** 自动清空状态，图标恢复播放

#### Scenario: 无波形

- **WHEN** 旧消息缺少波形
- **THEN** 使用平直占位条显示进度

### Requirement: 跨平台语音消息录制

语音消息录制与播放 SHALL 支持 macOS、Windows、Linux；录制输入 MUST 可按平台默认或环境变量覆盖。

#### Scenario: macOS 录制

- **WHEN** macOS 用户开始录音
- **THEN** 使用 avfoundation 默认输入

#### Scenario: Windows 录制

- **WHEN** Windows 用户开始录音
- **THEN** 使用 dshow 默认麦克风

#### Scenario: Linux 录制

- **WHEN** Linux 用户开始录音
- **THEN** 使用 PulseAudio default

#### Scenario: 设备覆盖

- **WHEN** 设置 `DGPUI_VOICE_INPUT="alsa|default"`
- **THEN** 录制使用指定格式与设备

#### Scenario: 非法覆盖

- **WHEN** 覆盖值缺少 `格式|设备`
- **THEN** 录制失败并提示配置格式

#### Scenario: 跨平台播放

- **WHEN** 播放语音消息
- **THEN** macOS 使用 afplay，Windows/Linux 使用 ffplay

### Requirement: 语音消息上传进度

语音消息上传 SHALL 显示真实字节进度并允许取消；取消或失败 MUST 保留录音预览。

#### Scenario: 显示进度

- **WHEN** 用户发送语音预览
- **THEN** 输入栏显示上传百分比与进度条

#### Scenario: 取消上传

- **WHEN** 用户在上传中点击取消
- **THEN** 停止分片上传并清理服务端任务

#### Scenario: 取消后保留

- **WHEN** 上传被取消
- **THEN** 录音回到预览状态，可重试或删除

#### Scenario: 上传失败

- **WHEN** 分片或完成请求失败
- **THEN** 提示错误并保留录音，不发送消息

#### Scenario: 成功清理

- **WHEN** 上传与消息发送成功
- **THEN** 删除临时录音文件

### Requirement: 语音消息暂停与续播

语音消息 SHALL 支持播放中暂停，并从暂停位置继续；同一时间 MUST 只播放一条。

#### Scenario: 暂停

- **WHEN** 播放中再次点击同一语音
- **THEN** 停止播放并保存当前位置，图标恢复为播放

#### Scenario: 继续

- **WHEN** 暂停后再次点击
- **THEN** 从保存位置继续播放

#### Scenario: 切换

- **WHEN** 播放或暂停中点击另一条语音
- **THEN** 停止旧语音并从新语音开头播放

#### Scenario: 自动结束

- **WHEN** 播放达到消息时长
- **THEN** 清空播放状态并复位波形

#### Scenario: 进度

- **WHEN** 播放中
- **THEN** 波形按当前位置着色，每 200ms 刷新

### Requirement: 语音消息拖动定位

语音消息 SHALL 支持在波形区域拖动定位；播放中 MUST 从新位置继续，暂停中 MUST 更新恢复位置。

#### Scenario: 播放中拖动

- **WHEN** 用户拖动波形到中间位置
- **THEN** 停止当前播放并从对应位置继续

#### Scenario: 暂停中拖动

- **WHEN** 用户暂停后拖动波形
- **THEN** 更新保存位置，恢复时从新位置播放

#### Scenario: 边界

- **WHEN** 拖到最左或最右
- **THEN** 位置分别 clamp 到 0 与时长，不越界

#### Scenario: 非当前语音

- **WHEN** 拖动其他语音波形
- **THEN** 不影响当前播放状态

#### Scenario: 进度同步

- **WHEN** 拖动完成
- **THEN** 波形着色与时间显示立即更新

### Requirement: 录制中的实时波形

录音时客户端 SHALL 根据实时 PCM 电平绘制波形；停止或取消后 MUST 清理。

#### Scenario: 实时反馈

- **WHEN** 用户开始录音并说话
- **THEN** 输入栏波形随音量变化，约每 0.2 秒更新

#### Scenario: 静音

- **WHEN** 输入无声音
- **THEN** 波形保持低电平，不阻塞录音

#### Scenario: 停止

- **WHEN** 用户停止录音
- **THEN** 实时波形清空，预览显示最终波形

#### Scenario: 取消

- **WHEN** 用户取消录音
- **THEN** 清空实时波形并删除临时文件

#### Scenario: 电平计算

- **WHEN** 对 16-bit PCM 计算电平
- **THEN** 结果在 0–100 之间，静音为 0

#### Scenario: 背压

- **WHEN** UI 消费慢于音频块
- **THEN** 丢弃旧电平而不是阻塞 ffmpeg

### Requirement: 语音消息音质与时长

语音消息 SHALL 使用 Ogg Opus 编码，录制时应用基础降噪/增益，最长 10 分钟。

#### Scenario: 编码

- **WHEN** 用户录制并发送语音
- **THEN** 文件为 Ogg Opus 64kbps VBR，MIME 为 audio/ogg

#### Scenario: 降噪与增益

- **WHEN** 录制输入包含底噪或音量偏小
- **THEN** 应用高通/低通、afftdn 与 dynaudnorm

#### Scenario: 实时波形

- **WHEN** 录制中查看波形
- **THEN** PCM 电平同样来自处理后音频

#### Scenario: 10 分钟

- **WHEN** 用户持续录音
- **THEN** 最长 10 分钟，UI 显示 10:00 上限

#### Scenario: 兼容

- **WHEN** 服务端接收语音消息
- **THEN** 时长不超过 600000ms，按音频附件保存

### Requirement: 语音消息转发与下载

语音消息 SHALL 支持转发后保持语音卡片，并 SHALL 支持下载音频到本地。

#### Scenario: 频道转发语音

- **WHEN** 用户把频道语音消息转发到另一个频道
- **THEN** 目标消息类型为 `voice`，保留时长、波形、音频附件与来源提示

#### Scenario: 私信转发语音

- **WHEN** 用户把语音消息转发到私信
- **THEN** 目标私信消息类型为 `voice`，保留时长、波形、音频附件与来源提示

#### Scenario: 私信语音类型

- **WHEN** 用户发送单个音频附件且 `type=voice`
- **THEN** 私信消息类型保持 `voice`，携带时长与波形，不被降级为普通附件

#### Scenario: 私信转发到频道

- **WHEN** 用户把私信语音消息转发到频道
- **THEN** 目标消息类型为 `voice`，保留时长、波形、音频附件与私信来源提示

#### Scenario: 离线转发

- **WHEN** 客户端处于离线/演示模式并转发语音消息
- **THEN** 本地转发消息仍显示语音卡片与波形

#### Scenario: 卡片下载

- **WHEN** 用户点击语音卡片的下载按钮
- **THEN** 拉取音频并弹出保存对话框，默认文件名为 `voice-<消息ID>.ogg`

#### Scenario: 菜单下载

- **WHEN** 用户在消息菜单选择「下载语音」
- **THEN** 行为与卡片下载一致，并显示下载/保存结果提示

#### Scenario: 无音频地址

- **WHEN** 语音消息缺少可下载地址
- **THEN** 提示无法下载，不弹出保存对话框

#### Scenario: 下载失败

- **WHEN** 音频拉取失败
- **THEN** 显示失败提示，播放状态不受影响

### Requirement: 语音消息播放速度

语音消息 SHALL 支持 0.5× / 1× / 1.5× / 2× 变速播放；播放中切换 MUST 从当前音频位置继续。

#### Scenario: 默认速度

- **WHEN** 用户首次播放语音消息
- **THEN** 按 1× 播放，卡片显示 `1×`

#### Scenario: 播放中切换

- **WHEN** 播放到 10 秒时切换到 2×
- **THEN** 从 10 秒位置按 2× 继续播放，不回到开头

#### Scenario: 暂停中切换

- **WHEN** 暂停在 10 秒时切换到 1.5×
- **THEN** 保持暂停，恢复时从 10 秒按 1.5× 播放

#### Scenario: 循环档位

- **WHEN** 用户连续点击速度按钮
- **THEN** 依次为 0.5× → 1× → 1.5× → 2× → 0.5×

#### Scenario: 进度同步

- **WHEN** 以 2× 或 0.5× 播放
- **THEN** 进度、波形着色与结束判断按实际音频位置更新

#### Scenario: 拖动定位

- **WHEN** 以非 1× 速度拖动波形
- **THEN** 从新位置继续使用当前速度播放

#### Scenario: 非当前语音

- **WHEN** 用户点击其他语音卡片的速度按钮
- **THEN** 只更新后续播放的默认速度，不打断当前语音

### Requirement: 语音播放速度持久化

语音播放速度 SHALL 写入用户偏好并在下次启动恢复；非法值 MUST 回退到 1×。

#### Scenario: 重启恢复

- **WHEN** 用户设为 1.5× 后重启客户端
- **THEN** 默认播放速度为 1.5×

#### Scenario: 切换即保存

- **WHEN** 用户切换速度
- **THEN** 偏好文件写入对应百分比

#### Scenario: 非法值

- **WHEN** 偏好中的速度不是 50/100/150/200
- **THEN** 忽略该值并使用 1×

### Requirement: 语音下载进度与取消

语音下载 SHALL 显示真实进度并允许取消。

#### Scenario: 已知长度

- **WHEN** 下载响应带 Content-Length
- **THEN** 提示条显示百分比并随字节更新

#### Scenario: 未知长度

- **WHEN** 响应没有 Content-Length
- **THEN** 提示条显示已下载 KB

#### Scenario: 取消

- **WHEN** 用户点击取消
- **THEN** 读取在下个分块停止，提示已取消，不弹保存框

#### Scenario: 新下载

- **WHEN** 已有下载进行中又发起新下载
- **THEN** 旧任务被取消，只保留新任务状态

#### Scenario: 完成

- **WHEN** 下载完成
- **THEN** 清除进度状态并弹出保存对话框

### Requirement: 语音消息键盘控制

语音卡片 SHALL 支持键盘播放与定位，且 MUST 不与文本输入冲突。

#### Scenario: 空格播放/暂停

- **WHEN** 语音卡片已选中且根元素聚焦，用户按空格
- **THEN** 开始或暂停播放

#### Scenario: 方向键定位

- **WHEN** 用户按左/右方向键
- **THEN** 从当前位置后退/前进 5 秒，并裁剪在 0 到时长之间

#### Scenario: Home/End

- **WHEN** 用户按 Home 或 End
- **THEN** 定位到开头或结尾

#### Scenario: 输入框聚焦

- **WHEN** 输入框正在输入
- **THEN** 空格与方向键保持文本输入行为，不控制语音

#### Scenario: 视觉提示

- **WHEN** 卡片成为键盘目标
- **THEN** 卡片显示强调边框

#### Scenario: 切换会话

- **WHEN** 用户切换频道或私信
- **THEN** 清除键盘目标

### Requirement: 语音消息自动转录

语音消息 SHALL 支持通过可配置 STT 服务转写为文字，并缓存结果。

#### Scenario: 已配置服务

- **WHEN** 用户点击语音卡片的「转写」
- **THEN** 服务端调用 STT 并返回文本，卡片显示转录内容

#### Scenario: 缓存命中

- **WHEN** 同一语音再次转写
- **THEN** 直接返回已缓存文本，不重复调用外部服务

#### Scenario: 未配置

- **WHEN** 缺少 `STT_BASE_URL` 或 `STT_API_KEY`
- **THEN** 返回 501，客户端提示未配置转录服务

#### Scenario: 非语音

- **WHEN** 对非语音消息请求转写
- **THEN** 返回 400

#### Scenario: 越权

- **WHEN** 用户无权限访问该消息
- **THEN** 返回 404

#### Scenario: 实时同步

- **WHEN** 转录成功
- **THEN** 频道/私信/群组收到对应消息更新事件

#### Scenario: 私信与群组

- **WHEN** 对私信或群组语音转写
- **THEN** 与频道行为一致

### Requirement: 语音播放缓存

语音播放 SHALL 按 URL 缓存音频文件，后续定位与续播 MUST 优先复用缓存。

#### Scenario: 首次播放

- **WHEN** 用户首次播放语音
- **THEN** 下载音频并写入缓存后播放

#### Scenario: 拖动定位

- **WHEN** 用户在同一语音上拖动或续播
- **THEN** 直接使用缓存文件，不重新下载

#### Scenario: 不同语音

- **WHEN** 播放另一条语音
- **THEN** 使用各自 URL 对应的缓存文件

#### Scenario: 缓存缺失

- **WHEN** 缓存文件被系统清理
- **THEN** 自动重新下载并重建缓存

### Requirement: 上传媒体安全扫描

上传完成前 SHALL 调用可配置扫描服务；恶意文件 MUST 被拒绝。

#### Scenario: 恶意文件

- **WHEN** 扫描返回 `clean=false`
- **THEN** 上传返回 400 且不写入存储

#### Scenario: 未配置

- **WHEN** `MEDIA_SCAN_URL` 为空
- **THEN** 跳过扫描，上传保持原行为

#### Scenario: 服务不可用放行

- **WHEN** 扫描超时且 `MEDIA_SCAN_FAIL_CLOSED=false`
- **THEN** 记录日志并允许上传

#### Scenario: 服务不可用拒绝

- **WHEN** 扫描超时且 `MEDIA_SCAN_FAIL_CLOSED=true`
- **THEN** 返回 503

#### Scenario: 分片上传

- **WHEN** 分片上传完成
- **THEN** 同样执行安全扫描

### Requirement: 图片附件自动预览开关

客户端 SHALL 提供自动预览图片附件的持久化开关，默认开启。

#### Scenario: 开启自动预览

- **WHEN** 自动预览开关开启且消息包含图片附件
- **THEN** 客户端自动请求并展示缩略图预览（沿用缓存与去重）

#### Scenario: 关闭自动预览

- **WHEN** 用户关闭「自动预览图片附件」
- **THEN** 消息图片附件不再自动请求缩略图、只显示占位图标；点击附件卡片仍可打开预览弹层按需加载

#### Scenario: 持久化与默认值

- **WHEN** 用户关闭后重启客户端，或旧偏好缺少该字段
- **THEN** 分别恢复关闭状态与默认开启；恢复默认设置重新开启
