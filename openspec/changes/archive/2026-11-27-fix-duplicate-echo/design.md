# Design

## Context

发送链路有三份同一消息的表示：本地乐观消息（无 id、有 nonce）、网关回显（有 id、应带 nonce）、
HTTP 响应（有 id、应带 nonce）。回显与响应到达顺序不确定，客户端必须只用 nonce/id 关联，
不能依赖顺序。

## Goals / Non-Goals

**Goals：** 任意到达顺序下同一条消息只占一个列表位置；历史重复数据自动收敛；投票同样幂等。

**Non-Goals：** 服务端 seq/游标重构、离线队列重放、跨设备已读合并。

## Decisions

- **单一合并函数**：`merge_message` 先按非空 id 匹配，再按 nonce 匹配，命中即覆盖；频道与私信共用，
  避免两套逻辑漂移。
- **水合不丢字段**：`message_from` / `dm_message_from` 都写入 `client_nonce`；这是回显能被关联的前提。
- **服务端补齐**：私信单条/列表序列化增加 `client_nonce`；投票创建接受 `client_nonce` 并先查重，
  命中直接返回已有消息（响应仍包含 poll）。
- **投票乐观消息**：客户端生成 `p{timestamp}-{len}` nonce 并随请求发送；响应优先按 nonce 定位，
  兼容旧的「空 id + poll」定位。
- **历史去重**：`dedupe_messages` 两两比较 id/nonce，遇到重复时若前一条无 id、后一条有 id，
  用后一条覆盖并删除后者，否则删除后者；启动恢复与结构刷新后执行。
- **顺序无关**：回显先到 → 按 nonce 覆盖乐观消息；响应先到 → 按 id 覆盖回显。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 误合并不同消息 | nonce 由客户端生成且只用于自己的发送；id 为服务端唯一 id |
| 历史去重 O(n²) | 单会话列表规模有限，仅在启动/结构刷新执行 |
| 旧客户端不带 nonce | 走 id 匹配；旧快照交给去重 |
| 投票 nonce 与消息 nonce 冲突 | 前缀 `p-`，且全局唯一索引兜底 |
