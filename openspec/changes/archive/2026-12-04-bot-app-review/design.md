# Design

## 审核状态机

`draft → pending → approved | rejected`，`rejected → pending` 可重新送审。

- 送审要求：名称 ≥ 2 字、描述 ≥ 20 字、分类合法、官网为 http/https。
- 审核中重复送审返回 409。
- 通过：`published=true`，写 `reviewed_at/reviewed_by`，进入公开目录。
- 拒绝：必须填写审核意见，`published=false`，通知开发者。
- 下架：开发者可撤回为草稿；已通过应用下架后需重新审核。

## 平台管理员

- `PLATFORM_ADMIN_EMAILS` 为逗号分隔邮箱；命中即拥有平台审核权限。
- `/users/@me` 返回 `platform_admin`，客户端据此显示审核页。
- 管理员接口需 `PLATFORM_ADMIN`，与服务器权限完全分离。

## 接口

- `POST /apps/{id}/submit`、`POST /apps/{id}/withdraw`
- `GET /admin/bot-apps?status=pending|approved|rejected|draft|all`
- `POST /admin/bot-apps/{id}/review`：`{decision: approve|reject, note}`
- `GET /apps` 只返回已通过应用，并带安装数、分类与官网。

## 取舍

- v1 用邮箱白名单，不新增平台角色表；自托管部署由运营方配置。
- 不做自动审核、截图与权限清单；后续可扩展审核材料。
