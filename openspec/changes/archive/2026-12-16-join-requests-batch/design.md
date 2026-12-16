# Design

- 提取 `_approve_pending_request` / `_reject_pending_request` 供单条与批量复用。
- 批量接口只提交一次 commit，事件在 commit 后按通过的成员逐个推送。
- 客户端「全部通过」仅在待处理数量 > 1 时展示，提交当前列表全部 ID。
- 结果提示与错误提示分开展示；成功后刷新结构、列表与角标。
