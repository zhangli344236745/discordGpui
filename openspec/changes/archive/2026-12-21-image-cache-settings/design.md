# Design

- `BoundedCache::len(&self) -> usize` 返回 `entries.len()`；`clear(&mut self)` 清空 entries 与 order。
- `DiscordApp::image_cache_len()` 返回 `emoji_images.len()`；`clear_image_cache(cx)` 先取 len，清空 `emoji_images` 与 `image_loading.borrow_mut()`，设置 `persist_note` 为「已清空图片缓存」或「图片缓存已为空」并 `cx.notify()`。
- 设置页 Data 页在「维护」后新增 `group("图片缓存")`：info_row 显示数量与上限，action_button `settings-data-clear-images` 调用清空。
