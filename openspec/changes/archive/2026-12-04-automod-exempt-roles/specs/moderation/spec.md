# Spec Delta

## MODIFIED Requirements

### Requirement: 自动审核规则管理

系统 SHALL 支持自动审核规则的创建、启停、改动作、改触发条件、角色豁免与删除。每条规则 MUST 属于一个服务器，动作限定为 `block` 或 `warn`，触发条件限定为 `keyword`、`link`、`mention_spam` 或 `rate`。关键词规则创建时关键词可为空，便于先建规则再补充；更新关键词为空 MUST 返回 400。链接规则 MUST 支持允许域名与单条链接上限；提及规则 MUST 支持提及人数阈值；频率规则 MUST 支持消息条数与时间窗；所有规则 MUST 支持最多 20 个服务器角色豁免。变更后 MUST 广播对应 `AUTOMOD_RULE_*` 事件。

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

### Requirement: 自动审核角色豁免

自动审核 SHALL 支持按服务器角色豁免规则。

#### Scenario: 豁免命中

- **WHEN** 成员拥有规则 `exempt_role_ids` 中的角色并发送命中内容
- **THEN** 该规则跳过，消息正常发送

#### Scenario: 仅豁免指定规则

- **WHEN** 成员只被规则 A 豁免，发送命中规则 B 的内容
- **THEN** 规则 B 仍正常拦截或警告

#### Scenario: 非法角色

- **WHEN** 创建或更新规则时提交不属于当前服务器的角色 id
- **THEN** 返回 400 且规则不变

#### Scenario: 数量限制

- **WHEN** 提交超过 20 个豁免角色
- **THEN** 返回 400

#### Scenario: 试跑

- **WHEN** 管理员调用试跑接口
- **THEN** 没有作者角色上下文，豁免不参与判定
