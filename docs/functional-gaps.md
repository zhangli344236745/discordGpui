# 功能审计与剩余缺口

> 审计日期：2026-11-27
> 范围：客户端 `src/`、后端 `server/app/`、主规格库 `openspec/specs/`。
> 说明：本文件只记录「已发现但尚未完成」的缺口，完成后应删除对应条目或标记为已完成。

## 本轮已闭环

| 功能 | 状态 | 说明 |
| --- | --- | --- |
| 消息转发 | ✅ | 在线走 `POST /messages/{id}/forward`，支持频道/私信来源与目标；离线保留本地演示 |
| 频道已读回执 | ✅ | 打开频道拉取 `/channels/{id}/read-states`，显示真实读者 |
| 私信已读回执 | ✅ | `GET /dms/{id}/read-states`，打开私信时刷新读者 |
| WebPush 投递 | ✅ | VAPID 配置后通知提交即异步投递，404/410 自动清理端点；未配置时保持 demo |
| 已读回执实时刷新 | ✅ | `READ_RECEIPT` / `DM_READ_RECEIPT` 事件，当前会话收到他人阅读即刷新 |
| 服务器自定义表情 | ✅ | 新增 `server_emojis` 表与 `/servers/{id}/emojis` 增删查；设置页真实上传/删除，消息 `:name:` 行内渲染 |
| 转发附件完整性 | ✅ | 转发复制附件/缩略图与投票（零票），保留 sticker/gif；私信目标仍只支持正文（私信无附件模型） |
| 贴纸与 GIF 真实资源 | ✅ | `/stickers`、`/gifs/search` 返回 Twemoji 生成的真实 PNG/动画 GIF；消息 `sticker_id`/`gif_id` 落库，客户端在线发送并缓存渲染 |

相关变更：`complete-forwarding-and-receipts`、`add-dm-read-receipts`、`add-webpush-delivery`、`add-live-read-receipts`、`add-server-emojis`、`forward-attachment-completeness`、`real-sticker-gif-assets`。

## 仍待完善

### P3：私信附件

- 现状：私信模型只有正文；转发带附件消息到私信会丢附件。
- 需要：`dm_messages` 附件关系、上传/发送/渲染链路。

### P3：订阅计费 / Boost 商业化

- 现状：`POST /servers/{id}/boost/subscribe` 明确返回 501，仅支持直接加成。
- 影响：符合当前 Demo 定位，但不是完整商用订阅。
- 需要：支付渠道、订阅状态、发票/退款；优先级低于产品核心。

### P3：主题“跟随系统”验证

- 现状：客户端有 `ThemeChoice::System`，启动时通过 `window.appearance()` 判断；
  需确认在线模式重启与系统外观变化时是否都正确跟随。
- 需要：补一个手动/自动验证；必要时监听系统外观变化事件。

## 建议实施顺序

1. 私信附件（P3，补齐转发到私信的最后一段）
2. 订阅计费（P3，依赖商业决策）
3. 主题跟随系统验证（P3，需真机验证）

每项开始前先建 OpenSpec change，完成后归档并更新本文件。
