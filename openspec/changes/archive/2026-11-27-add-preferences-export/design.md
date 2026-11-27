# Design

## Context

应用已有大量 UI 偏好字段，散落在 `DiscordApp`；数据页已有文件选择/保存动作。`rfd` 已在附件选择
中使用，可直接用于偏好文件对话框。

## Goals / Non-Goals

**Goals：** 一套可读 JSON 快速迁移界面偏好；导入可部分覆盖。

**Non-Goals：** 导出聊天内容/服务器/令牌、云端同步、版本迁移器、自动备份。

## Decisions

- `persist::Preferences`：`version` + 全部 `Option<T>` 字段：
  - 主题存稳定 key（dark/light/system），不存中文文案；
  - 音量 `u8`，导入时 clamp；
  - serde 默认忽略未知字段。
- 导出填满所有字段；导入只应用 `Some`，统计应用项数并显示结果与路径。
- 主题通过 `set_theme` 应用，保证色板与 gpui-component 主题同步。
- 文件对话框使用 `rfd::FileDialog`，默认文件名 `discord-gpui-preferences.json`。
- 导出内容明确不含消息/服务器/好友，避免用户误以为会迁移数据。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 旧/新版本字段不兼容 | 全部字段可选，未知字段忽略 |
| 音量越界 | 导入 clamp 0–100 |
| 用户误选非 JSON | 解析失败提示，不修改现有设置 |
| 在线模式偏好持久化另有缺口 | 导出/导入本身即时生效；后续可单独做偏好文件自动保存 |
