# Design

## Context

`preferences_notice` 与 `Preferences` 已存在；导出/导入只作用于当前进程。应用已实现按账号的
`scroll-memory-*.json`、`notification-mutes-*.json`，可复用同样的路径与 0600 写入方式。

## Goals / Non-Goals

**Goals：** 主题/通知/音量/显示选项跨重启保持；导入结果自动落盘。

**Non-Goals：** 云端同步、偏好版本迁移器、加密偏好文件、多窗口实时同步。

## Decisions

- 文件：`session_file.with_file_name("preferences-<me_id>.json")`。
- `apply_preferences_fields` 负责非主题字段并返回主题选择；导入时立刻 `set_theme`，
  启动时存入 `pending_theme`，在 `Render::render` 拿到 Window 后应用一次。
- `autosave_preferences` 在每帧调用：
  - 仅 `AuthStatus::Ready`；
  - 序列化当前偏好，与 `saved_preferences_json` 比较；
  - 变化时写入并更新基线。
- 启动加载后把基线设为“加载并应用后的当前偏好”，避免首帧把默认值写回覆盖文件。
- 导入路径复用 `apply_preferences_fields`，下一帧自动保存。
- 登出清空 `saved_preferences_json` 与 `pending_theme`。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 每帧序列化开销 | 仅十几个字段，可忽略 |
| 首帧写回默认覆盖导入/旧文件 | 加载后先设基线，主题应用后再比较 |
| 主题在 Render 中切换触发重绘 | `pending_theme.take()` 保证只执行一次 |
| 文件损坏 | 反序列化失败视为无偏好，保留默认 |
