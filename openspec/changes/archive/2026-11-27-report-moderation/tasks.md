# Tasks

## 1. 举报入口

- [x] 1.1 ReportDto 与举报 API 封装
- [x] 1.2 消息菜单「举报消息」（仅频道）
- [x] 1.3 举报弹层：原因/详情/校验/提交
- [x] 1.4 成功提示与失败提示

## 2. 审核队列

- [x] 2.1 服务器设置「举报」分类与导航
- [x] 2.2 待处理/全部筛选与刷新
- [x] 2.3 解决/解决并删除/驳回/升级
- [x] 2.4 无权限与空列表提示

## 3. 验证

- [x] 3.1 `pytest tests/test_compliance.py`
- [x] 3.2 `cargo test`
- [x] 3.3 `client-e2e`
- [x] 3.4 `openspec validate report-moderation --strict`
