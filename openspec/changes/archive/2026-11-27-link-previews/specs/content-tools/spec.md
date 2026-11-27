# Spec Delta

## ADDED Requirements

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
