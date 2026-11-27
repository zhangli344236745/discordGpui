# Proposal

## Why

贴纸与 GIF 一直是纯客户端演示数据：色块 + emoji 字形，既不加载真实图片，也不落库，
换设备或重启就丢失。审计把它列为 P2「贴纸与 GIF 真实资源」。

## What Changes

- 新增静态资源目录 `server/assets/catalog/`，由 `/catalog` 挂载：
  - 24 张贴纸 PNG（3 个包：日常 / 猫咪 / 礼物）。
  - 20 个动画 GIF（热门 / 反应 / 搞怪 / 动物）。
  - 基础图形来自 Twemoji（CC-BY 4.0），生成脚本 `scripts/build-catalog-assets.py` 可重复产出，
    运行时不访问外网。
- 新增 `services/catalog.py` 作为唯一目录清单，提供 id、名称、分类、标签与绝对 URL；
  `CATALOG_BASE_URL` 可配置。
- 接口：
  - `GET /stickers`：按包返回贴纸与 URL。
  - `GET /gifs/search`：返回带 `id/tags/url` 的 GIF 列表；`GET /gifs` 保持分类计数。
- 发消息支持 `sticker_id` / `gif_id`：服务端校验目录并写入 `payload.sticker` / `payload.gif`，
  `msg_type` 为 `sticker` / `gif`；附件/贴纸/GIF 互斥。
- 客户端：
  - 登录后拉取目录并预解码全部图片（含动画 GIF 多帧），失败保留本地种子回退。
  - 贴纸/GIF 弹层优先显示真实图片；在线点击走接口落库并复用乐观消息/重试机制。
  - 消息卡片按 `payload` 渲染真实贴纸与动图；离线演示仍用 emoji 占位。

**BREAKING**：无。GIF 搜索响应新增字段；客户端不传新字段时行为不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `content-tools`：真实贴纸/GIF 目录、消息持久化与渲染。

## Impact

- **后端**：`app/services/catalog.py`、`app/api/v1/system.py`、`app/api/v1/messages.py`、
  `app/schemas/message.py`、`app/main.py`、`app/config.py`、`server/assets/catalog/`、
  `server/tests/test_content.py`。
- **客户端**：`src/data/models.rs`、`src/data/persist.rs`、`src/net/dto.rs`、`src/net/api.rs`、
  `src/net/hydrate.rs`、`src/app.rs`、`src/ui/chat/{messages,sticker_picker,gif_picker}.rs`。
- **脚本**：`scripts/build-catalog-assets.py`。
- **验证**：`pytest`、`ruff`、`cargo test`、`client-e2e`、`openspec validate --strict`。
