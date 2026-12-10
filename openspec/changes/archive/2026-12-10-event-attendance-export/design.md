# Design

## 接口

- `GET /events/{id}/attendees` 新增字段：
  - `checked_in`：是否签到；
  - `checked_in_at`：签到时间，未签到为 null。
- 其余字段保持不变，additive。

## 客户端

- 非离线演示活动在卡片底部显示下载按钮。
- 点击后先选择保存路径，再请求报名列表。
- CSV 表头：`user_id,display_name,checked_in,checked_in_at,rsvp_at`。
- 签到值输出 `yes/no`；空时间留空。
- 成功/失败提示复用活动通知条。

## 取舍

- 不在服务端生成文件，避免临时文件与清理。
- 离线演示活动没有真实用户 ID，隐藏导出入口。
