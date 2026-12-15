# Design

- 探索页模式状态 `discover_templates_mode`；进入探索页默认服务器模式。
- 首次切到模板模式拉取 50 条并缓存；再次切换不重复请求。
- 搜索沿用探索页搜索框，在已加载模板上做本地过滤。
- 模板卡片「用模板创建」复用 `open_create_server` + `use_public_template`，保证与热门模板路径一致。
