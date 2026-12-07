# Design

## 节假日

表 `automod_holidays`：server_id、date（YYYY-MM-DD）、name、created_by，唯一索引 (server_id,date)。

规则 `holiday_mode`：

- `normal`：按原定时窗口；
- `active`：节假日忽略每日时段/星期，但绝对时间窗口仍生效；
- `inactive`：节假日整条规则跳过。

扫描时按 UTC 当天查询一次节假日。

## 值班

`servers.oncall_user_id` / `oncall_note`：

- 值班人必须是服务器成员；
- 新举报创建后发送 `report_oncall` 通知；
- 普通审核通知跳过值班人，避免重复；
- 值班人清空后恢复普通通知。

## 客户端

- 规则详情新增节假日策略 chips；
- 自动审核页底部新增节假日列表/添加与值班联系人选择；
- 值班备注留空会清除。

## 取舍

- v1 节假日是单日，不支持区间；
- 值班是单联系人，不做轮班表；
- 节假日按 UTC 判断，与定时窗口一致。
