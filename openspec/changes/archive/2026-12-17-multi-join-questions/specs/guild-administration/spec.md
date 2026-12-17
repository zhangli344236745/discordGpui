# Spec Delta

## MODIFIED Requirements

### Requirement: 入群问题

服务端 SHALL 支持服务器设置最多 3 个入群问题，并在加入申请中记录整组问题与回答快照。

#### Scenario: 设置问题

- **WHEN** 管理员 PATCH `join_question`
- **THEN** 去除首尾空白并保存（≤200 字），同步为首题并写入 `join_questions` 单元素列表

#### Scenario: 发现页申请

- **WHEN** 开启审批且服务器有问题，用户带 `answers` 加入
- **THEN** 申请按当前问题数量记录 `questions` 快照与等长 `answers`（截断/补空），并同步首题到 `question` / `answer`

#### Scenario: 重复申请

- **WHEN** 用户再次申请
- **THEN** 整组覆盖 `questions` 与 `answers` 快照

#### Scenario: 邀请申请

- **WHEN** 用户通过邀请申请加入
- **THEN** 记录全部问题快照，`answers` 为等长空串，`question` / `answer` 保持首题兼容字段

#### Scenario: 管理列表

- **WHEN** 管理员查看待处理或分页的加入申请
- **THEN** 每条返回 `questions` / `answers`，并保留 `question` / `answer` 首题字段

#### Scenario: 多问题设置

- **WHEN** 管理员 PATCH `join_questions` 并传入 1–3 个非空问题（每个 1–200 字）
- **THEN** 去除首尾空白保存有序列表，`join_question` 同步为首题

#### Scenario: 多问题校验

- **WHEN** 传入超过 3 个问题或包含空白/超长问题
- **THEN** 分别返回 422 或 400，且不修改现有问题

#### Scenario: 清空与单题兼容

- **WHEN** 传入 `join_questions: []` 或仅传旧字段 `join_question`
- **THEN** 清空列表并同步首题为空，或按单题列表保存并同步 `join_questions`
