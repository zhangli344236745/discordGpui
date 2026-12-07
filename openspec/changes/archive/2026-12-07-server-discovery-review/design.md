# Design

## 状态机

`draft → pending → approved | rejected`，`rejected → pending` 可重提。

- 提交要求简介 ≥20 字；
- 审核中重复提交 409；
- 通过后设置 `is_public=true`；
- 拒绝后设置 `is_public=false` 并记录意见；
- 所有者可撤回为 draft。

## 列表与加入

- 发现页列表要求 `is_public AND discovery_status=approved`；
- 已知服务器 ID 仍可通过邀请/发现接口加入，避免影响既有邀请流程。

## 客户端

- 概览卡片显示状态与审核意见；
- 平台管理员设置页新增服务器审核队列；
- 拒绝意见必填。

## 取舍

- 不做自动审核；
- 不限制服务器名称敏感词；
- 提交不接受截图等材料。
