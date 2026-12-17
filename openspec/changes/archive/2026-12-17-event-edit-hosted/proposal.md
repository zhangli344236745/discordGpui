# Proposal

## Why

服务端已提供 `PATCH /events/{id}` 编辑活动标题、描述、分类、落地频道、开始时间与时长，但客户端没有编辑入口；同时日程筛选缺少「我发起的」，在线活动发起人显示也只识别演示值「你」。

## What Changes

- 客户端新增 `update_event` API 请求构造器，复用创建活动表单编辑已有活动。
- 活动卡片为本人发起的未结束活动提供「编辑」按钮；编辑表单回填标题、描述、分类、真实落地频道、开始偏移与时长，提交后调用 `PATCH /events/{id}`，失败保留表单并提示，成功后关闭并刷新结构。
- 离线/演示模式本地更新活动；编辑同样校验标题、真实落地频道与服务器归属。
- 活动同步时依据服务端 `starts_at` 计算准确的相对开始分钟数，保证编辑回填与状态显示一致。
- 日程筛选新增「我发起的」并同步计数；发起人识别支持「你」、当前显示名与用户名。
- 更新 OpenSpec 与 roadmap，并补充解析与发起人识别测试。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：客户端活动编辑、「我发起的」筛选与发起人识别。

## Impact

- **服务端**：无接口变更（复用既有 `PATCH /events/{id}`）。
- **客户端**：`net/api.rs`、`net/hydrate.rs`、`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
