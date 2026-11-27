# custom-emojis Specification

## Purpose

为服务器提供自定义表情：管理员可上传图片、成员可读列表、消息用 `:name:` 渲染真实图片，
并具备名称/类型/大小/数量约束与权限校验。

## Requirements

### Requirement: 服务器表情存储

系统 SHALL 为每个服务器保存自定义表情，记录名称、上传者、存储 key、MIME 与大小；
同一服务器内名称 MUST 唯一，且表情文件 MUST 独立于原附件生命周期。

#### Scenario: 上传表情

- **WHEN** 管理员用已完成的 PNG 附件登记名为 `smile` 的表情
- **THEN** 返回 201 与 `id/name/mime/size/url`，文件保存到表情专用 key

#### Scenario: 同名冲突

- **WHEN** 同一服务器再次登记 `smile`
- **THEN** 返回 409，不创建新记录

#### Scenario: 原附件删除

- **WHEN** 表情创建后上传者删除原附件
- **THEN** 表情仍可通过其 URL 访问

### Requirement: 表情校验与配额

系统 SHALL 校验表情名称、图片类型、单文件大小与数量上限；不满足时 MUST 拒绝并说明原因。

#### Scenario: 非法名称

- **WHEN** 名称为 `Bad Name` 或长度不足 2
- **THEN** 返回 422，不写入记录

#### Scenario: 非图片

- **WHEN** 引用的附件 MIME 不在 PNG/JPEG/GIF/WebP 内
- **THEN** 返回 400，`field=attachment_id`

#### Scenario: 超过大小

- **WHEN** 附件大于 `EMOJI_MAX_BYTES`
- **THEN** 返回 413 `PAYLOAD_TOO_LARGE`

#### Scenario: 达到数量上限

- **WHEN** 服务器已有 `EMOJI_LIMIT` 个表情仍继续上传
- **THEN** 返回 400，提示先删除旧表情

### Requirement: 表情权限

读取表情 SHALL 对服务器成员开放；创建与删除 MUST 要求 `MANAGE_SERVER`。

#### Scenario: 普通成员读取

- **WHEN** 普通成员请求表情列表
- **THEN** 返回 200 与按名称排序的列表

#### Scenario: 普通成员写入

- **WHEN** 缺少 `MANAGE_SERVER` 的成员上传或删除
- **THEN** 返回 403，不产生副作用

### Requirement: 消息内表情渲染

客户端 SHALL 把消息正文中的 `:name:` 解析为当前服务器已缓存的表情图片，并在文本行内渲染；
未知名称或图片未加载时 MUST 保留原文，不影响其它内容。

#### Scenario: 命中表情

- **WHEN** 消息包含 `今天 :party: 完成`
- **THEN** `:party:` 位置显示 22px 表情图片，前后文本保持原顺序

#### Scenario: 未知名称

- **WHEN** 消息包含 `:not_exist:` 或当前服务器没有该表情
- **THEN** 按普通文本显示，不插入图片

#### Scenario: 图片加载失败

- **WHEN** 表情 URL 请求失败或解码失败
- **THEN** 该名称保留为文本，消息其余部分正常显示

### Requirement: 服务器设置真实管理

服务器设置「表情」页 SHALL 在线时展示服务端列表，并支持上传本地图片与删除；离线时 MUST 回退到本地演示数据。

#### Scenario: 上传流程

- **WHEN** 管理员在设置页选择图片文件
- **THEN** 客户端先上传附件再登记表情，成功后列表刷新并显示图片

#### Scenario: 删除

- **WHEN** 管理员点击某个表情的删除
- **THEN** 调用删除接口，成功后列表移除该表情

#### Scenario: 失败提示

- **WHEN** 上传或删除返回错误
- **THEN** 设置页显示可读错误信息，现有列表保持不变

#### Scenario: 离线

- **WHEN** 客户端未登录或未连接服务端
- **THEN** 设置页仍可本地移除/恢复演示表情

### Requirement: 自定义表情选择器

表情选择器 SHALL 在插入模式展示当前服务器的自定义表情，点击 MUST 插入 `:name:` 到输入框。

#### Scenario: 已加载图片

- **WHEN** 当前服务器有自定义表情且图片已缓存
- **THEN** 选择器显示「服务器表情」区域与图片，点击插入 `:name:`

#### Scenario: 图片未加载

- **WHEN** 表情存在但图片尚未解码
- **THEN** 显示 `:name:` 文本，点击同样插入

#### Scenario: 回应模式

- **WHEN** 用户对消息添加回应
- **THEN** 不展示服务器表情区域，行为与之前一致

### Requirement: 自定义表情输入补全

客户端 SHALL 在用户输入 `:前缀` 时展示当前服务器的匹配表情，点击后 MUST 插入完整 `:name:`。

#### Scenario: 输入前缀

- **WHEN** 用户输入 `:par` 且服务器有 `party`
- **THEN** 弹出候选列表，点击后插入 `:party: `

#### Scenario: 无匹配

- **WHEN** 前缀没有匹配任何服务器表情
- **THEN** 不显示候选，不影响正常输入

#### Scenario: 已有闭合冒号

- **WHEN** 用户已输入 `:party:`
- **THEN** 不再提示补全

#### Scenario: 图片未加载

- **WHEN** 候选对应图片尚未解码
- **THEN** 显示 `:name:` 文本，点击仍可插入
