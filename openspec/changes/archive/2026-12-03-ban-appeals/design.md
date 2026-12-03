# Design

## 数据

`ban_appeals`：server_id、user_id、reason、status（pending/approved/rejected）、reviewed_by、review_note、reviewed_at、created_at。

## 接口

- `POST /servers/{id}/appeals`：仅被封禁用户；重复提交返回已有 pending。
- `GET /servers/{id}/appeals`：`MANAGE_SERVER`。
- `PATCH /servers/{id}/appeals/{id}`：`MANAGE_SERVER`；通过时删除 Ban 记录。

## 客户端

- 发现页加入返回 403 且包含「封禁」时自动打开申诉弹窗。
- 弹窗要求至少 10 个字符。
- 服务器设置新增「申诉」分类，列出待处理与历史，支持通过/拒绝。

## 取舍

- 不提供申诉撤回；待处理期间不能重复提交。
- 通过后用户需重新从发现页/邀请加入，不自动恢复成员关系。
