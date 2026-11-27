# Design

## Context

`server_emoji_cache` 保存当前服务器表情（含 URL），`emoji_images` 保存已解码图片；
表情选择器当前只渲染常量 `EMOJIS`，忽略 `app`。

## Goals / Non-Goals

**Goals：** 一键插入服务器表情，避免手打；图片缺失时仍可插入。

**Non-Goals：** 最近使用、搜索、跨服共享、自定义表情作为回应图片。

## Decisions

- **只在插入模式展示**：`emoji_target.is_none()` 时加入「服务器表情」区；
  回应模式仍使用系统 emoji，避免把 `:name:` 当作回应文本。
- **缓存优先**：`emoji_images` 命中显示图片，否则显示 `:name:` 文本，仍可点击插入。
- **插入方法**：新增 `insert_custom_emoji(name)`，拼接 `:name:` 并关闭选择器；
  服务端消息解析已有。
- **不主动拉取**：表情列表在打开服务器/设置页时刷新；选择器只读缓存。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 图片未加载时观感 | 显示名称文本，不阻塞插入 |
| 名称与系统 emoji 冲突 | 自定义使用 `:name:` 语法，与字符 emoji 不冲突 |
| 离线/无服务器 | 缓存为空时不渲染该区域 |
