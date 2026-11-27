# Spec Delta

## ADDED Requirements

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
