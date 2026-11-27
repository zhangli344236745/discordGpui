# Tasks

## 1. 转发后端

- [x] 1.1 统一 origin 字段（label/is_dm/server/channel）
- [x] 1.2 私信目标写入 DM 表、更新已读、通知并广播
- [x] 1.3 私信来源转发到频道/私信
- [x] 1.4 测试频道→频道、频道→私信、私信→频道

## 2. 客户端转发

- [x] 2.1 `api::forward_message`
- [x] 2.2 在线走接口、离线本地插入
- [x] 2.3 频道/私信水合 `forward_from`

## 3. 已读回执

- [x] 3.1 read-states 返回 name/color
- [x] 3.2 客户端 DTO/API/刷新
- [x] 3.3 按 last_read 填充读者与 Read/Delivered

## 4. 验证

- [x] 4.1 `pytest tests/test_content.py` 通过
- [x] 4.2 `cargo test` 通过
- [x] 4.3 `client-e2e.sh` 13 项不回归
- [x] 4.4 `openspec validate complete-forwarding-and-receipts --strict` 通过
