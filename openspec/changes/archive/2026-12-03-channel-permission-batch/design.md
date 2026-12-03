# Design

## 接口

`POST /api/v1/servers/{server_id}/overrides/batch`

```json
{ "channel_ids": ["c1", "c2"], "items": [{ "role_id": "...", "permission": "SEND_MESSAGES", "state": "deny" }] }
```

- `channel_ids` 1–50，必须都属于该服务器。
- 逐频道校验 `MANAGE_CHANNELS`；角色需可由操作者管理。
- 对每个频道执行与单频道相同 upsert/删除逻辑。
- 广播一次 `PERMISSIONS_UPDATE`。

## 客户端

- 弹层底部「批量应用」展开目标频道多选。
- 使用当前角色六项本地状态作为批量内容。
- 应用成功提示频道数量，关闭选择并刷新当前频道。

## 取舍

- 不提供独立预览批量结果；当前频道预览仍可用。
- 不做跨服务器批量。
