# Spec Delta

## MODIFIED Requirements

### Requirement: 自动审核规则管理

系统 SHALL 支持自动审核规则的创建、启停、改动作、改触发条件、角色/频道/分类豁免、定时窗口、导入导出与删除。每条规则 MUST 属于一个服务器，动作限定为 `block` 或 `warn`，触发条件限定为 `keyword`、`link`、`mention_spam` 或 `rate`。关键词规则创建时关键词可为空；更新关键词为空 MUST 返回 400。链接规则 MUST 支持允许域名与单条链接上限；提及规则 MUST 支持提及人数阈值；频率规则 MUST 支持消息条数与时间窗；所有规则 MUST 支持最多 20 个角色、频道与分类豁免，以及可选的生效/结束时间。变更后 MUST 广播对应 `AUTOMOD_RULE_*` 事件。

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

### Requirement: 自动审核定时生效

自动审核 SHALL 支持规则在指定时间窗口内生效。

#### Scenario: 尚未开始

- **WHEN** 规则 `active_from` 晚于当前时间
- **THEN** 规则跳过，消息正常发送

#### Scenario: 已结束

- **WHEN** 规则 `active_until` 早于当前时间
- **THEN** 规则跳过

#### Scenario: 窗口内

- **WHEN** 当前时间位于 `active_from` 与 `active_until` 之间
- **THEN** 规则正常拦截或警告

#### Scenario: 长期生效

- **WHEN** 两个时间都为空
- **THEN** 规则不受时间限制

#### Scenario: 非法时间

- **WHEN** 时间不是 ISO 8601 或生效时间不早于结束时间
- **THEN** 返回 400

#### Scenario: 导入校验

- **WHEN** 导入规则包含非法时间窗口
- **THEN** 整个导入返回 400，不创建部分规则
