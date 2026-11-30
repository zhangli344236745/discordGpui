# Tasks

## 1. 后端

- [x] 1.1 改名接口（群主）与持久化自动名称
- [x] 1.2 加人接口（≤10）
- [x] 1.3 移除/退出接口与群主转移、空群删除
- [x] 1.4 按成员推送 UPDATE，被移除者 REMOVE
- [x] 1.5 群消息 attachment_ids 绑定与序列化
- [x] 1.6 测试：改名权限、加人、退出、附件

## 2. 客户端

- [x] 2.1 群信息弹层：改名、成员、移除/退出、加好友
- [x] 2.2 标题栏成员入口与成员数
- [x] 2.3 群消息附件上传、发送与渲染
- [x] 2.4 GROUP_DM_UPDATE / GROUP_DM_REMOVE 处理
- [x] 2.5 隐藏群内不支持的消息工具栏

## 3. 验证

- [x] 3.1 `pytest tests/test_group_dm.py`（3 passed）
- [x] 3.2 `ruff`
- [x] 3.3 `cargo test`
- [x] 3.4 `client-e2e`
- [x] 3.5 `openspec validate group-dm-v2 --strict`
