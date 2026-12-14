# Design

- `auto` 仅作为客户端策略，实际翻译请求仍发送 zh/en。
- 检测范围使用 CJK 基本区（U+4E00–U+9FFF）。
- 服务端只校验并同步 `auto` 代码。
