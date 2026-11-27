# Spec Delta

## ADDED Requirements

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
