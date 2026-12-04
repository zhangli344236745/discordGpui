# Spec Delta

## MODIFIED Requirements

### Requirement: 自动审核规则管理

系统 SHALL 支持自动审核规则的创建、启停、改动作、改触发条件、角色/频道/分类豁免、绝对与每日定时窗口、导入导出与删除。每条规则 MUST 属于一个服务器，动作限定为 `block` 或 `warn`，触发条件限定为 `keyword`、`link`、`mention_spam` 或 `rate`。关键词规则创建时关键词可为空；更新关键词为空 MUST 返回 400。链接规则 MUST 支持允许域名与单条链接上限；提及规则 MUST 支持提及人数阈值；频率规则 MUST 支持消息条数与时间窗；所有规则 MUST 支持最多 20 个角色、频道与分类豁免，以及可选的绝对/每日时间窗口。变更后 MUST 广播对应 `AUTOMOD_RULE_*` 事件。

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

### Requirement: 自动审核每日重复时段

自动审核 SHALL 支持每天重复的生效时段。

#### Scenario: 时段内

- **WHEN** 当前 UTC 时间位于 `daily_from` 与 `daily_until` 之间
- **THEN** 规则参与扫描

#### Scenario: 时段外

- **WHEN** 当前时间不在每日时段内
- **THEN** 规则跳过

#### Scenario: 跨午夜

- **WHEN** `daily_from=22:00`、`daily_until=06:00` 且当前为 23:00 或 05:00
- **THEN** 规则参与扫描

#### Scenario: 与绝对窗口叠加

- **WHEN** 规则同时配置绝对窗口与每日时段
- **THEN** 只有两者都满足才生效

#### Scenario: 非法配置

- **WHEN** 只填写一个时间、开始等于结束或格式不是 HH:MM
- **THEN** 返回 400
