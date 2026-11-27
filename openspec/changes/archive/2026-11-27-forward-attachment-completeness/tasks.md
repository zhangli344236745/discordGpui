# Tasks

## 1. 后端复制逻辑

- [x] 1.1 `_copy_blob` 复制文件到 `forward/` 新 key
- [x] 1.2 `_copy_forward_attachments` 复制附件与缩略图，缺失时跳过
- [x] 1.3 `_copy_forward_poll` 深拷贝题目/选项/状态，不复制选票
- [x] 1.4 转发分支保留 sticker/gif 与 `forward_attachment_count`
- [x] 1.5 私信来源转发不访问空消息对象

## 2. 测试

- [x] 2.1 转发带附件消息，副本 id 不同且两份文件都存在
- [x] 2.2 转发投票得到零票副本，原投票票数不变
- [x] 2.3 既有频道/私信转发用例保持通过

## 3. 验证与归档

- [x] 3.1 `pytest`（115 passed）
- [x] 3.2 `ruff` 无告警
- [x] 3.3 `openspec validate forward-attachment-completeness --strict`
- [x] 3.4 更新 `docs/functional-gaps.md` 并归档
