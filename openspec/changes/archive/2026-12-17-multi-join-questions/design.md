# Design

## 数据模型

- `servers.join_questions: JSON[list[str]]`（默认 `[]`），`servers.join_question` 继续保存首题以兼容旧客户端和旧查询。
- `join_requests.questions: JSON[list[str]]`、`join_requests.answers: JSON[list[str]]`（默认 `[]`），`question` / `answer` 继续保存首题快照。

## 校验规则

- 设置：`join_questions` 最多 3 项（Pydantic 422）；每项去首尾空白后必须 1–200 字（否则 400）；允许传空列表清空。传 `join_question` 时按单题列表处理并同步 `join_questions`。
- 申请：`answers` 最多 3 项（Pydantic 422）；按当前问题数量截断/补空串，每项去空白后截断到 500 字；旧字段 `answer` 仅作为第一题回答的回退来源。
- 邀请申请：记录服务器当前全部问题快照，回答列表为等长空串。

## 兼容读取

- 响应始终带 `join_questions`（或 `questions`/`answers`）与 `join_question`（或 `question`/`answer`）。
- 客户端 hydrate 时若新列表为空且旧字段非空，推导为单元素列表。
- 客户端申请行与弹层优先使用新列表；旧列表为空时回退旧字段；回答列表为空时仅第一题回退 `answer`，其余视为未回答。

## 客户端交互

- 服务器概览展示当前问题列表（带「移除」），未满 3 个时显示输入框与「添加问题」；保存失败回滚本地列表并刷新结构。
- 发现页审批且有问题时打开弹层：按问题数量渲染最多 3 个输入框（Enter 任一项均提交全部）；无问题保持直接加入。
- 入群申请行逐题展示问题与回答，空回答显示「未回答」；多题加序号，单题保持原格式。
