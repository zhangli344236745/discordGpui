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
| 私信附件 | ✅ | 私信可发送附件，序列化返回附件列表；转发到私信/从私信转发均复制附件 |
| 系统外观跟随 | ✅ | 运行中订阅窗口外观变化，仅「跟随系统」时重算色板与组件主题；最终视觉确认见下方 P3 |
| 附件真实预览与多附件 | ✅ | 图片附件加载缩略图/原图，多附件全部渲染；通用按需图片缓存与去重 |
| 发送端多附件 | ✅ | 文件对话框多选（≤10），顺序上传后一条消息发送；失败整体重试 |
| 私信贴纸/GIF | ✅ | 私信 `sticker_id`/`gif_id` 落库并按 payload 渲染，与频道行为一致 |
| 桌面系统通知 | ✅ | macOS 通知中心横幅，受开关/免打扰/频道级别过滤；未知会话首条私信改为缓冲补入 |

相关变更：`complete-forwarding-and-receipts`、`add-dm-read-receipts`、`add-webpush-delivery`、`add-live-read-receipts`、`add-server-emojis`、`forward-attachment-completeness`、`real-sticker-gif-assets`、`dm-attachments`、`attachment-preview-multi`、`multi-attachment-upload`、`dm-sticker-gif`、`desktop-notifications`。

## 仍待完善

### P3：订阅计费 / Boost 商业化

- 现状：`POST /servers/{id}/boost/subscribe` 明确返回 501，仅支持直接加成。
- 影响：符合当前 Demo 定位，但不是完整商用订阅。
- 需要：支付渠道、订阅状态、发票/退款；优先级低于产品核心。

### P3：主题“跟随系统”最终视觉确认

- 现状：启动时通过 `pending_theme` + `window.appearance()` 应用；运行中已订阅
  `observe_window_appearance`，系统切换深浅色会重新应用色板与组件主题。
- 剩余：自动化环境无法触发系统外观事件，建议真机切换一次 macOS 外观做最终视觉确认。
- 相关变更：`follow-system-appearance`。

## 建议实施顺序

1. 订阅计费（P3，依赖商业决策）
2. 主题跟随系统验证（P3，需真机验证）

每项开始前先建 OpenSpec change，完成后归档并更新本文件。
