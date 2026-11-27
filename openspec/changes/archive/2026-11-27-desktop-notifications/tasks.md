# Tasks

## 1. 系统通知

- [x] 1.1 `should_alert` 与音效条件拆分
- [x] 1.2 `osascript` 通知、转义与 120 字截断
- [x] 1.3 频道/私信触发点与空正文占位
- [x] 1.4 `desktop_notifications` 偏好字段、设置页开关、导出导入
- [x] 1.5 非 macOS 空实现

## 2. 私信缓冲

- [x] 2.1 未知 `dm_id` 消息进入缓冲（上限 50）
- [x] 2.2 结构刷新后补入

## 3. 验证与归档

- [x] 3.1 `cargo test`（78 passed）
- [x] 3.2 `client-e2e` 通过
- [x] 3.3 真机私信触发系统通知横幅（截图确认）
- [x] 3.4 `openspec validate desktop-notifications --strict`
