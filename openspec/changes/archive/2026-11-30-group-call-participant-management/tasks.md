# Tasks

## 1. 后端

- [x] 1.1 参与者 `muted` 字段与 Alembic 迁移
- [x] 1.2 静音/取消静音接口（发起人或群主）
- [x] 1.3 移出参与者接口与 `GROUP_CALL_KICKED` 事件
- [x] 1.4 通话响应与广播携带 `muted`
- [x] 1.5 pytest 覆盖权限、静音状态与移出

## 2. 客户端

- [x] 2.1 DTO/API 封装静音与移出
- [x] 2.2 参与者列表、静音/移出操作（权限内）
- [x] 2.3 本人被静音自动关麦；收到 KICKED 断开并提示
- [x] 2.4 视频宫格 4 路分页与聚焦/还原
- [x] 2.5 离开通话清理分页与聚焦

## 3. 验证

- [x] 3.1 `pytest`
- [x] 3.2 `ruff check`
- [x] 3.3 `cargo test`
- [x] 3.4 client-e2e
- [x] 3.5 `openspec validate --all --strict`
