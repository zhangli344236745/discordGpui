# Design

- `FolderDrag(usize)` 由文件夹标题产生，`FolderDrag` 落点把 `from` 移到目标下标（remove + insert），再整体 PUT 顺序。
- `ServerRailDrag(String)` 由服务器图标产生，落到文件夹卡片调用 `set_folder_server(include=true)`。
- 文件夹卡片同时登记两种落点；标题仍是点击折叠入口。
- 拖影为 2×2 透明元素，避免遮挡栏内布局。
- 目标下标只允许 `[0, len)`，原地放置不触发请求。
