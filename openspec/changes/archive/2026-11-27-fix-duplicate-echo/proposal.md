# Proposal

## Why

发送消息后本地会出现两份：客户端先插入乐观消息，服务端回显与 HTTP 响应随后到达。回显在数量上
先于响应时，客户端无法把回显关联到乐观消息，于是追加一条，响应再把乐观消息替换成同一条，
最终两条同 id 消息并存。根因是水合时丢掉了 `client_nonce`，私信回显甚至没有携带该字段。

## What Changes

- 客户端水合保留 `client_nonce`：
  - 频道 `message_from`；
  - 私信 `dm_message_from`。
- 私信序列化补齐 `client_nonce`（单条与列表），`DmMessageDto` 同步新增字段。
- 统一消息合并规则 `merge_message`：同 id 或同 nonce 视为同一条，覆盖而非追加；
  频道与私信共用。
- 投票也接入幂等：
  - `PollCreate` 支持 `client_nonce`，重复请求返回已有消息；
  - 客户端乐观投票消息携带 nonce，响应按 nonce 替换。
- 历史快照去重：启动恢复与结构刷新后清理同 id / 同 nonce 的重复消息，优先保留有服务端 id 的副本。

**BREAKING**：无。新增可选字段；旧快照自动去重。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `realtime-gateway`：回显去重与幂等键关联。

## Impact

- **后端**：`services/dm.py`、`schemas/content.py`、`api/v1/content.py`、`tests/test_dm.py`、
  `tests/test_content.py`。
- **客户端**：`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`（新增合并/去重/水合测试）。
