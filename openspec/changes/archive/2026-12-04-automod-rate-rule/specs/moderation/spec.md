# Spec Delta

## MODIFIED Requirements

### Requirement: 自动审核规则管理

系统 SHALL 支持自动审核规则的创建、启停、改动作、改触发条件与删除。每条规则 MUST 属于一个服务器，动作限定为 `block` 或 `warn`，触发条件限定为 `keyword`、`link`、`mention_spam` 或 `rate`。关键词规则创建时关键词可为空，便于先建规则再补充；更新关键词为空 MUST 返回 400。链接规则 MUST 支持允许域名与单条链接上限；提及规则 MUST 支持提及人数阈值；频率规则 MUST 支持消息条数与时间窗。变更后 MUST 广播对应 `AUTOMOD_RULE_*` 事件。

#### Scenario: 新建规则

- **WHEN** 有 `MANAGE_SERVER` 的管理员创建 `action=block` 且含 3 个关键词的规则
- **THEN** 返回规则与关键词列表，规则对该服务器后续发送立即生效

#### Scenario: 空关键词

- **WHEN** 创建关键词规则时关键词数组为空
- **THEN** 规则正常创建但不命中任何消息；更新关键词为空数组时返回 400，原关键词保持不变

#### Scenario: 停用规则

- **WHEN** 管理员把规则 `enabled` 改为 false
- **THEN** 该规则不再参与扫描，历史命中记录不变

#### Scenario: 无权限管理

- **WHEN** 无 `MANAGE_SERVER` 的成员调用规则写接口
- **THEN** 系统返回 403 `MISSING_PERMISSION`

## ADDED Requirements

### Requirement: 跨消息频率规则

自动审核 SHALL 支持按成员在服务器内的消息频率触发动作。

#### Scenario: 达到频率上限

- **WHEN** 频率规则为 2 条 / 60 秒，成员已发送 2 条消息后再发第 3 条
- **THEN** 按 `block` 返回 422 或按 `warn` 返回警告

#### Scenario: 未达上限

- **WHEN** 窗口内消息数低于上限
- **THEN** 消息正常发送

#### Scenario: 编辑消息

- **WHEN** 成员编辑已发送消息
- **THEN** 频率规则不参与判定

#### Scenario: 试跑

- **WHEN** 管理员调用自动审核试跑接口
- **THEN** 频率规则因缺少作者上下文而跳过

#### Scenario: 跨频道统计

- **WHEN** 成员在同一服务器的不同频道短时间内连续发言
- **THEN** 频率按服务器汇总统计
