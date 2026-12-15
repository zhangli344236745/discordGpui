# Design

- 共享 `menu_item` 的 label 收紧为 `&'static str` 并在内部调用 `t`；动态名（如好友分组）使用不翻译的 `menu_item_text`。
- 已有调用方传入 `t(...)` 时再次翻译为恒等，不影响中文或英文。
- `form_field` 同时翻译标题与提示；`action_button` 翻译按钮文字。
- 新译文保持简短，避免撑破 200px 菜单宽度。
