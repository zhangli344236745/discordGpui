# Tasks

## 1. 后端模型与迁移

- [x] 1.1 `group_dms` / `group_dm_members` / `group_dm_messages`
- [x] 1.2 迁移 `g7b8c9d0e1f2`
- [x] 1.3 事件 `GROUP_DM_CREATE` / `GROUP_DM_MESSAGE_CREATE`

## 2. 后端接口

- [x] 2.1 创建（成员/上限/名称兜底）
- [x] 2.2 列表摘要（未读/最近消息）
- [x] 2.3 消息列表分页与发送（nonce/限流）
- [x] 2.4 read 与 typing
- [x] 2.5 `tests/test_group_dm.py`

## 3. 客户端

- [x] 3.1 DTO/API/水合
- [x] 3.2 群组状态、会话键/标题/成员数
- [x] 3.3 消息加载、发送、历史分页、已读
- [x] 3.4 网关事件与 typing
- [x] 3.5 私信侧栏群组区与创建弹层
- [x] 3.6 群组视图隐藏 1:1 通话，附件给出提示

## 4. 验证

- [x] 4.1 `pytest tests/test_group_dm.py`（2 passed）
- [x] 4.2 `ruff`
- [x] 4.3 `cargo test`
- [x] 4.4 `client-e2e`
- [x] 4.5 `openspec validate group-dms --strict`
