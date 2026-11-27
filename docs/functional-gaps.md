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

相关变更：`complete-forwarding-and-receipts`、`add-dm-read-receipts`、`add-webpush-delivery`、`add-live-read-receipts`。

## 仍待完善

### P1：服务器自定义表情

- 现状：服务器设置里的自定义表情是本地种子，可移除/恢复；无上传、无服务端存储。
- 影响：消息里不能使用真正的服务器表情，重启/换端丢失。
- 需要：`emoji` 上传端点（存储/配额/MIME）、服务器表情列表接口、消息 `:name:` 解析与渲染。
- 规格方向：`client-server-content` 或新增 `commercial-media` 扩展。

### P2：贴纸与 GIF 真实资源

- 现状：客户端种子贴纸/GIF 以色块 + emoji 占位，不加载真实图片。
- 影响：视觉上仍是演示；无法与真实资源服务对接。
- 需要：贴纸包/GIF 提供方接口、图片缓存、失败占位与尺寸约束。
- 规格方向：`client-server-content` 内容工具扩展。

### P2：转发内容完整性

- 现状：只复制正文，附件/ sticker / GIF / 投票不随转发复制。
- 影响：转发附件消息会丢内容。
- 需要：服务端复制附件引用或深拷贝、客户端来源渲染兼容。
- 规格方向：`client-realtime` / `commercial-media`。

### P3：订阅计费 / Boost 商业化

- 现状：`POST /servers/{id}/boost/subscribe` 明确返回 501，仅支持直接加成。
- 影响：符合当前 Demo 定位，但不是完整商用订阅。
- 需要：支付渠道、订阅状态、发票/退款；优先级低于产品核心。

### P3：主题“跟随系统”验证

- 现状：客户端有 `ThemeChoice::System`，启动时通过 `window.appearance()` 判断；
  需确认在线模式重启与系统外观变化时是否都正确跟随。
- 需要：补一个手动/自动验证；必要时监听系统外观变化事件。

## 建议实施顺序

1. 自定义表情上传与消息解析（P1，内容生态）
2. 转发附件完整性（P2）
3. 贴纸/GIF 真实资源（P2，工作量大）
4. 订阅计费（P3，依赖商业决策）

每项开始前先建 OpenSpec change，完成后归档并更新本文件。
