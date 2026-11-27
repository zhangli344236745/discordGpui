# Proposal

## Why

频道消息已接入真实已读回执，但私信消息仍永远显示「已送达」，因为缺少私信已读位置接口与客户端刷新。

## What Changes

- 新增 `GET /dms/{dm_id}/read-states`：返回双方 `last_read`、显示名、头像色与已读时间。
- 客户端打开/加载私信时拉取并填充自己消息的读者列表。
- 复用频道回执的「读者非空 → 已读，否则已送达」规则。

**BREAKING**：无。新增端点。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `direct-messaging`：补充私信已读回执。

## Impact

- **后端**：`server/app/api/v1/dms.py`、`server/tests/test_dm.py`。
- **客户端**：`src/net/api.rs`、`src/app.rs`、`README.md`。
- **验证**：`pytest tests/test_dm.py`、`cargo test`、`client-e2e.sh`。
