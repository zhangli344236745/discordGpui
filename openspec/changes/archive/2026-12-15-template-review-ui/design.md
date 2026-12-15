# Design

- 新增 `SettingsSection::TemplateReview`，仅在 `me.platform_admin` 时出现在侧栏。
- 进入分类时请求待处理举报；加载中/空/失败分别提示。
- 下架调用 resolve(`takedown`)，驳回调用 resolve(`reject`)；成功后重新拉取。
- 举报状态、模板当前是否下架直接展示。
