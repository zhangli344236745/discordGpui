# Design

- 菜单卡片宽度 232，芯片自动换行。
- 当前服务器所属文件夹由 `folder_of_server(active_server_name)` 定位。
- 复用 `set_folder_server`，保留互斥、乐观更新与失败回滚。
- 「未分组」只在服务器属于某文件夹时才有实际动作。
