# Tasks

## 1. 服务端

- [x] 1.1 READY 增加 `replayed` / `gap`
- [x] 1.2 游标过期与非法游标测试

## 2. 客户端

- [x] 2.1 READY 处理 gap 并触发结构刷新
- [x] 2.2 当前频道/私信最近 50 条对账
- [x] 2.3 窗口内替换、历史与乐观消息保留、空 id 排末尾
- [x] 2.4 单元测试覆盖窗口对账

## 3. 验证

- [x] 3.1 `cargo test`（83 passed）
- [x] 3.2 `pytest`（含 gateway/search）
- [x] 3.3 `client-e2e`
- [x] 3.4 `openspec validate recover-gateway-gaps --strict`
