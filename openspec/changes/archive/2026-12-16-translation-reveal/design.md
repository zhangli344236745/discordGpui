# Design

- `revealed_translations: HashSet<String>` 以消息键存储；ID 为空时使用 `local:作者:时间:正文`。
- 原文渲染条件增加「该消息已临时展开」。
- 按钮只在全局 `translation_hide_original` 开启且消息有译文时出现。
- 不持久化，重启或切换全局设置后自然回到默认隐藏。
