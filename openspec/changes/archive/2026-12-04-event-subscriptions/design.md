# Design

## 数据

`event_subscriptions`：server_id、url、secret、events JSON、active、created_by、last_event_id、last_status、last_error、last_delivery_at。

## 投递

- 遍历启用订阅，取该服务器 `GatewayEvent.id > last_event_id`，每次最多 20 条。
- 事件过滤为空表示全部。
- POST JSON `{id,event,server_id,data,created_at}`。
- Header `X-DGPUI-Signature: sha256=<hmac>`。
- 无论成功失败都推进游标，记录状态/错误，保证不阻塞后续事件。

## 客户端

- 服务器设置新增「事件订阅」：URL、密钥、创建、删除、最近状态。
- v1 订阅全部事件；后端支持事件过滤。

## 取舍

- 不做重试队列；失败只记录并跳过。
- 密钥明文存储用于签名，接口仅 MANAGE_SERVER 可见。
