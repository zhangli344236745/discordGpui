# Design

- `server_icon` 接收 app、URL、徽标、颜色、尺寸与 cx，返回 `AnyElement`。
- 内部复用 `ensure_image` 缓存；图片填满容器并 Cover 裁切。
- 无图时按尺寸计算字号与圆角。
- 各调用方只传业务字段，不再自行拼装图片/徽标分支。
