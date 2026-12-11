# Design

- `dialog_inner` 接受 `Option<AnyElement>` 横幅，插入标题与副标题之间。
- 原 `dialog` 传 None，所有既有调用不受影响。
- 邀请弹层用 `ensure_image` 加载横幅，96px Cover。
