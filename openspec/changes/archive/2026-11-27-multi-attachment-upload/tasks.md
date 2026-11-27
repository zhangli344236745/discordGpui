# Tasks

## 1. 状态与选择

- [x] 1.1 `attachment_drafts` / `pending_uploads` 列表化
- [x] 1.2 `pick_files()` 多选与 10 个上限
- [x] 1.3 演示附件弹层支持多选去重
- [x] 1.4 切换会话清空待上传路径、草稿保留首个附件

## 2. 发送与重试

- [x] 2.1 `upload_all` 顺序上传全部文件
- [x] 2.2 频道/私信发送使用全部 file_id
- [x] 2.3 `failed_uploads` 保存列表，重试重新上传全部
- [x] 2.4 附件条逐个展示

## 3. 验证与归档

- [x] 3.1 `cargo test`（78 passed）
- [x] 3.2 `client-e2e` 通过
- [x] 3.3 `openspec validate multi-attachment-upload --strict`
- [ ] 3.4 真机文件对话框多选做一次视觉确认（自动化无法操作原生对话框）
