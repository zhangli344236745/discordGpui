# Design

## Context

`scroll_memory_path()` 已能按账号给出文件路径，`scroll_memory` 是内存映射。数据页已有快照
路径、规模与维护按钮，可复用 `info_row` 与 `action_button`。

## Goals / Non-Goals

**Goals：** 让用户看到浏览位置存到哪里、有多少条，并能一键清除。

**Non-Goals：** 编辑单条记忆、导出/导入、按会话删除。

## Decisions

- 展示路径直接复用 `scroll_memory_path_display()`，避免 UI 拼路径。
- 「已记忆会话」显示 `scroll_memory.len()`。
- 清除时同时：
  - `scroll_memory.clear()`
  - `remove_file(path)`（文件不存在也视为成功）
  - `persist_note` 写明结果
  - `cx.notify()`，让「回到最新」浮标立即消失
- 顶部说明「只保存消息 id，不包含正文」，降低隐私误解。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 离线模式没有路径 | 显示「仅在线模式保存」，按钮仍清内存 |
| 删除文件失败 | 仍清空内存，并提示「文件不存在 / 已清空」 |
| 误清后无法恢复旧位置 | 属于有意重置，按钮文案明确 |
