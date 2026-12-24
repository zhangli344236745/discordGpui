# content-tools Specification

## Purpose

定义消息之上的内容形态：投票、话题、跨频道与私信书签、论坛帖子与回帖。它让聊天区、论坛页、话题面板和书签面板共享同一套稳定身份与权限规则。

## Requirements

### Requirement: 投票的创建与选项

系统 SHALL 在文字频道内创建投票消息，选项数量 MUST 为 2–10 个且标签非空。投票 MUST 记录单选/多选、创建者与关闭状态，并与一条消息原子创建。

#### Scenario: 创建单选投票

- **WHEN** 有 `SEND_MESSAGES` 的成员提交问题与 3 个选项
- **THEN** 返回消息 id 与投票对象，频道内广播 `MESSAGE_CREATE`，投票卡显示 0 票

#### Scenario: 选项不足

- **WHEN** 请求只包含 1 个选项或空标签
- **THEN** 系统返回 400 `VALIDATION_ERROR`，消息与投票都不落库

#### Scenario: 无发送权限

- **WHEN** 无 `SEND_MESSAGES` 的成员创建投票
- **THEN** 系统返回 403 `MISSING_PERMISSION`

### Requirement: 投票的计票与结束

单选投票 MUST 用新选项替换旧选项；多选投票 MUST 支持逐项切换。关闭后的投票 MUST 拒绝新投票并保持结果不变。关闭操作仅限发起人或具备 `MANAGE_MESSAGES` 的用户。

#### Scenario: 单选改票

- **WHEN** 用户先投选项 A 再投选项 B
- **THEN** A 的计数减一、B 加一，该用户只保留 B

#### Scenario: 多选切换

- **WHEN** 用户在多选投票中再次点击已选选项
- **THEN** 该选项的投票被取消，其余选择保留

#### Scenario: 关闭后投票

- **WHEN** 投票已关闭，用户仍尝试投票
- **THEN** 系统返回 409 `CONFLICT`

#### Scenario: 非发起人关闭

- **WHEN** 既非发起人也无 `MANAGE_MESSAGES` 的用户尝试关闭投票
- **THEN** 系统返回 403 `MISSING_PERMISSION`

### Requirement: 话题的创建与回复

系统 SHALL 允许从一条消息开启唯一话题，并在话题内追加回复。话题对象 MUST 暴露原消息上下文、回复列表与回复计数；回复 MUST 校验频道 `VIEW_CHANNEL` 与 `SEND_MESSAGES`。

#### Scenario: 开启话题

- **WHEN** 成员对一条普通消息调用 `POST /messages/{id}/threads`
- **THEN** 创建话题并返回原消息与空回复列表，消息上出现「0 条回复」标记

#### Scenario: 重复开启

- **WHEN** 同一消息已有话题，再次调用创建
- **THEN** 系统返回 409 `CONFLICT` 与既有话题 id

#### Scenario: 追加回复

- **WHEN** 成员在话题内回复
- **THEN** 写入回复、`reply_count` 加一，并广播 `THREAD_UPDATE`

#### Scenario: 无权查看

- **WHEN** 非频道成员请求 `GET /threads/{id}`
- **THEN** 系统返回 404 `NOT_FOUND`

### Requirement: 书签的稳定身份与跨端同步

书签 MUST 以消息的稳定 id 为身份，覆盖频道消息与私信消息，不得以正文反查。保存/取消 MUST 幂等，并广播 `BOOKMARK_UPDATE` 供多端同步。原消息被删除后，书签项 MUST 以墓碑形式展示而不是消失。

#### Scenario: 保存频道消息

- **WHEN** 用户对频道消息调用 `PUT /bookmarks/{message_id}` 且 `saved=true`
- **THEN** 写入书签，`GET /bookmarks` 中出现该条并带频道/服务器信息

#### Scenario: 保存私信消息

- **WHEN** 用户保存一条私信消息
- **THEN** 书签列表以私信来源展示，仍可按消息 id 跳回原会话

#### Scenario: 重复保存

- **WHEN** 用户对已保存消息再次保存
- **THEN** 返回成功且不产生重复项，`saved` 状态不变

#### Scenario: 原消息已删除

- **WHEN** 用户查看的书签指向已软删消息
- **THEN** 书签仍在列表中，正文显示为「原消息已删除」，跳转不报 500

### Requirement: 论坛帖子列表与排序

系统 SHALL 在论坛频道按 `recent/popular/unanswered` 排序返回帖子，置顶帖 MUST 恒在最前，并支持关键词与标签过滤。排序 MUST 稳定且支持游标分页。

#### Scenario: 置顶恒前

- **WHEN** 帖子同时包含置顶与非置顶项
- **THEN** 无论排序方式，置顶项都出现在非置顶项之前

#### Scenario: 未回应筛选

- **WHEN** 使用 `sort=unanswered`
- **THEN** 只返回 `reply_count=0` 的帖子

#### Scenario: 关键词搜索

- **WHEN** 携带 `q` 查询
- **THEN** 标题或正文命中的帖子被返回，大小写不敏感

### Requirement: 论坛发帖、回帖与锁定

系统 SHALL 支持发帖（标题、正文、最多 5 个标签）、回帖、置顶、锁定与删除。锁定后 MUST 拒绝新回帖并返回 403；作者或具备 `MANAGE_MESSAGES` 的用户可编辑/删除。

#### Scenario: 发帖

- **WHEN** 有 `SEND_MESSAGES` 的成员在论坛频道发帖
- **THEN** 创建帖子与标签，`reply_count=0`，列表按当前排序可见

#### Scenario: 标签超限

- **WHEN** 提交 6 个标签
- **THEN** 系统返回 400 `VALIDATION_ERROR`，帖子不落库

#### Scenario: 锁定后回帖

- **WHEN** 帖子 `locked=true` 时成员尝试回帖
- **THEN** 系统返回 403 `MISSING_PERMISSION`，不新增回复

#### Scenario: 回帖计数

- **WHEN** 成员成功回帖
- **THEN** `reply_count` 加一，`last_activity_at` 更新，列表排序随之变化

#### Scenario: 他人删帖

- **WHEN** 非作者且无 `MANAGE_MESSAGES` 的用户删除帖子
- **THEN** 系统返回 403 `MISSING_PERMISSION`

### Requirement: 频道热门标签补全

系统 SHALL 按使用频次返回指定论坛频道的高频标签，供发帖输入框补全，结果 MUST 去重并按频次降序。

#### Scenario: 标签补全

- **WHEN** 请求 `GET /channels/{id}/tags`
- **THEN** 返回最多 20 个去重标签及使用次数，不含其他频道标签

### Requirement: 贴纸与 GIF 真实资源目录

系统 SHALL 提供贴纸包与 GIF 目录接口，返回稳定的 id、名称、分类与可直接访问的图片 URL；
资源 MUST 由服务端静态提供，运行时不依赖第三方网络。

#### Scenario: 拉取贴纸包

- **WHEN** 客户端请求 `GET /stickers`
- **THEN** 返回 3 个包及其贴纸，每项含 `id/name/pack/emoji/url`，URL 可 200 访问

#### Scenario: GIF 目录

- **WHEN** 客户端请求 `GET /gifs/search`
- **THEN** 返回 20 个 GIF，含 `id/title/category/tags/url`，URL 返回 `GIF89a` 内容

#### Scenario: 分类筛选

- **WHEN** 请求 `GET /gifs/search?category=动物`
- **THEN** 只返回动物分类的 GIF

### Requirement: 贴纸 / GIF 消息落库

客户端 SHALL 通过 `sticker_id` 或 `gif_id` 发送贴纸/GIF 消息；服务端 MUST 校验目录并写入
`payload`，使其他客户端与重启后的会话都能渲染。

#### Scenario: 发送贴纸

- **WHEN** 用户发送 `sticker_id=laugh`
- **THEN** 返回 `type=sticker`，`payload.sticker.url` 指向该贴纸，正文可为空

#### Scenario: 发送 GIF

- **WHEN** 用户发送 `gif_id=party`
- **THEN** 返回 `type=gif`，`payload.gif.title` 为「庆祝」

#### Scenario: 未知 id

- **WHEN** `sticker_id` 不在目录中
- **THEN** 返回 404，不创建消息

#### Scenario: 内容互斥

- **WHEN** 同时提交附件、贴纸或 GIF
- **THEN** 返回 400 `VALIDATION_ERROR`

### Requirement: 客户端真实渲染与回退

客户端 SHALL 登录后加载目录并渲染真实贴纸/动图；目录或图片不可用时 MUST 回退到 emoji/色块占位，
聊天与发送不受影响。

#### Scenario: 在线发送贴纸

- **WHEN** 用户在在线频道点击贴纸
- **THEN** 立即显示乐观消息，服务端确认后替换为落库消息，其它客户端实时收到

#### Scenario: 动画 GIF

- **WHEN** 消息包含动画 GIF
- **THEN** 卡片播放多帧动画；加载失败时显示色块 + emoji

#### Scenario: 离线

- **WHEN** 客户端未登录
- **THEN** 使用本地种子贴纸/GIF，点击仍生成本地演示消息

### Requirement: 链接预览抓取

系统 SHALL 在消息含 http(s) URL 且发送者有嵌入权限时异步抓取页面元数据并缓存；
抓取 MUST 限制目标、大小与时间，不得访问私有网络地址。

#### Scenario: 抓取成功

- **WHEN** 消息包含一个公开 https 链接
- **THEN** 消息 payload 出现 `embeds[0]`（标题/摘要/图片/站点名），并通过 MESSAGE_UPDATE 推送

#### Scenario: 内网地址

- **WHEN** 链接指向 127.0.0.1、10.x、localhost 或非 80/443 端口
- **THEN** 不发起请求，消息保持无预览

#### Scenario: 非 HTML / 超大页面

- **WHEN** 响应不是 text/html 或超过 512KB
- **THEN** 放弃解析，缓存失败 1 小时后重试

#### Scenario: 缓存命中

- **WHEN** 同一 URL 在 7 天内再次出现
- **THEN** 直接使用缓存，不重复请求

#### Scenario: 无权限

- **WHEN** 发送者既无 `EMBED_LINKS` 也无 `ADMINISTRATOR`
- **THEN** 不抓取，不生成预览

#### Scenario: 编辑消息

- **WHEN** 作者把正文改成新链接
- **THEN** 清除旧预览并重新抓取

### Requirement: 链接预览渲染

客户端 SHALL 把消息的 `payload.embeds` 渲染为预览卡；图片不可用时 MUST 仍显示文字信息。

#### Scenario: 有图预览

- **WHEN** 嵌入包含 image 且可加载
- **THEN** 卡片显示预览图、站点名、标题、摘要与域名

#### Scenario: 无图预览

- **WHEN** 嵌入没有 image
- **THEN** 只显示文字卡片

#### Scenario: 点击打开

- **WHEN** 用户点击预览卡
- **THEN** 使用系统浏览器打开该 http(s) 链接，非 http(s) 不执行

### Requirement: 频道慢速模式

文字频道 SHALL 支持 0–21600 秒慢速模式；普通成员在窗口内重复发送 MUST 被拒绝，拥有管理消息或管理频道权限的成员 MUST 豁免。

#### Scenario: 设置慢速

- **WHEN** 管理员将频道慢速设为 60 秒
- **THEN** 频道树返回 `slowmode_seconds=60`，写入审核日志

#### Scenario: 普通成员连续发送

- **WHEN** 普通成员在 60 秒内发送第二条消息
- **THEN** 返回 429，`Retry-After` 为剩余秒数，消息不落库

#### Scenario: 管理员豁免

- **WHEN** 拥有 `MANAGE_CHANNELS` 的成员连续发送
- **THEN** 消息正常创建，不受慢速限制

#### Scenario: 关闭慢速

- **WHEN** 管理员设为 0
- **THEN** 成员可立即连续发送

#### Scenario: 客户端提示

- **WHEN** 用户发送后仍在冷却期
- **THEN** 客户端阻止发送并提示剩余秒数；冷却结束自动恢复

#### Scenario: 设置失败

- **WHEN** 慢速设置请求失败
- **THEN** 客户端回滚本地值并提示错误

### Requirement: 聊天记录导出

用户 SHALL 能把当前频道、私信或群组私信的聊天记录导出为 JSON；导出 MUST 遵循会话权限并包含未删除消息。

#### Scenario: 导出频道

- **WHEN** 有 `VIEW_CHANNEL` 权限的用户导出文字频道
- **THEN** 返回按时间正序的完整消息、频道信息与导出时间

#### Scenario: 导出私信

- **WHEN** 私信成员导出该私信
- **THEN** 返回双方消息与私信对象信息

#### Scenario: 导出群组

- **WHEN** 群组成员导出该群组
- **THEN** 返回群组消息与群组名称

#### Scenario: 越权导出

- **WHEN** 无 `VIEW_CHANNEL` 权限或非会话成员请求导出
- **THEN** 返回 404，不泄露会话内容

#### Scenario: 客户端保存

- **WHEN** 用户点击标题栏导出按钮并选择保存位置
- **THEN** 写入格式化 JSON，文件名包含会话类型、名称与时间戳

#### Scenario: 取消保存

- **WHEN** 用户在保存对话框中取消
- **THEN** 不发起导出请求，也不显示成功提示

#### Scenario: 离线导出

- **WHEN** 客户端处于离线/演示模式
- **THEN** 导出当前已加载消息快照，并标注为本地导出

#### Scenario: 导出失败

- **WHEN** 服务端请求失败或写盘失败
- **THEN** 显示失败提示，不生成半截文件

### Requirement: 消息翻译

消息 SHALL 支持通过可配置翻译服务转换为当前界面语言，并缓存译文。

#### Scenario: 翻译频道消息

- **WHEN** 用户在消息菜单选择「翻译消息」
- **THEN** 调用翻译服务并在正文下方显示译文

#### Scenario: 缓存命中

- **WHEN** 同一消息再次翻译为同一语言
- **THEN** 直接返回缓存，不重复调用

#### Scenario: 私信与群组

- **WHEN** 翻译私信或群组消息
- **THEN** 与频道行为一致并广播更新

#### Scenario: 未配置

- **WHEN** 缺少翻译服务配置
- **THEN** 返回 501，客户端提示未配置

#### Scenario: 空消息

- **WHEN** 消息没有文本
- **THEN** 菜单不显示翻译入口

#### Scenario: 越权

- **WHEN** 用户无权访问消息
- **THEN** 返回 404

### Requirement: 话题回复搜索

客户端 SHALL 在话题面板的回复列表提供按回复人或正文搜索的过滤入口。

#### Scenario: 过滤回复

- **WHEN** 用户在话题回复搜索框输入关键字
- **THEN** 只显示回复人或正文包含该关键字（不区分大小写、忽略首尾空白）的回复，原消息上下文与回复计数保持不变

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的回复
- **THEN** 显示「没有匹配的回复。」；清空关键字后恢复显示全部回复
