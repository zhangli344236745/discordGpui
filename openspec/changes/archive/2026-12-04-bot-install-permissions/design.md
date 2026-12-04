# Design

## 令牌语义

- `bot_tokens.permissions` 为 `NULL`：历史安装，不启用安装级限制。
- 数组：安装时授予的权限，Bot 请求必须落在该集合内。
- 安装未传权限时授予应用声明的全部权限；应用未声明（旧应用）写入 `NULL`。

## 校验

新增 `bot_install` 依赖：

- 仅当 `Authorization: Bot <token>` 时返回安装记录。
- 端点按需注入；JWT 请求得到 `None`。

发送消息：

1. 解析频道并确认 Bot 已安装在该服务器，否则 404。
2. 需要 `SEND_MESSAGES`。
3. `attachment_ids` 非空或 `voice_duration_ms` 存在时需要 `ATTACH_FILES`。
4. 再执行原有的角色权限、超时、慢速模式、自动审核等检查。

## 轮换

轮换令牌时复制旧令牌的 `permissions`，避免重新安装后意外提权或降权。

## 取舍

- 当前只有发送消息接口接受 Bot 令牌，因此本轮只覆盖该入口。
- 不改变服务器角色权限；安装权限与角色权限取交集。
