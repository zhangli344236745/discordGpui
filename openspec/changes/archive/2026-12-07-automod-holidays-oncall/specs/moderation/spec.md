# Spec Delta

## MODIFIED Requirements

### Requirement: 自动审核规则管理

系统 SHALL 支持自动审核规则的创建、启停、改动作、改触发条件、角色/频道/分类豁免、绝对/每日定时窗口与星期筛选、节假日策略、导入导出与删除。每条规则 MUST 属于一个服务器，动作限定为 `block` 或 `warn`，触发条件限定为 `keyword`、`link`、`mention_spam` 或 `rate`。关键词规则创建时关键词可为空；更新关键词为空 MUST 返回 400。链接规则 MUST 支持允许域名与单条链接上限；提及规则 MUST 支持提及人数阈值；频率规则 MUST 支持消息条数与时间窗；所有规则 MUST 支持最多 20 个角色、频道与分类豁免、可选时间窗口与星期选择，以及 `normal`/`active`/`inactive` 节假日策略。变更后 MUST 广播对应 `AUTOMOD_RULE_*` 事件。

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

### Requirement: 节假日例外

服务器 SHALL 维护节假日期，并允许规则在节假日改变定时行为。

#### Scenario: 节假日全天生效

- **WHEN** 当天是节假日且规则 `holiday_mode=active`
- **THEN** 忽略每日时段与星期，规则参与扫描（绝对窗口仍判断）

#### Scenario: 节假日停用

- **WHEN** 当天是节假日且规则 `holiday_mode=inactive`
- **THEN** 规则跳过

#### Scenario: 普通策略

- **WHEN** 当天是节假日且规则 `holiday_mode=normal`
- **THEN** 按原时间窗口判断

#### Scenario: 重复日期

- **WHEN** 添加已存在的节假日期
- **THEN** 返回 409

#### Scenario: 数量限制

- **WHEN** 已有 90 个节假日仍添加
- **THEN** 返回 400

### Requirement: 值班联系人

服务器 SHALL 能设置一名值班联系人，用于接收举报提醒。

#### Scenario: 设置值班人

- **WHEN** 管理员选择服务器成员并保存
- **THEN** 返回值班人与备注

#### Scenario: 非成员

- **WHEN** 选择非服务器成员
- **THEN** 返回 400

#### Scenario: 举报通知

- **WHEN** 服务器产生新举报且已设置值班人
- **THEN** 值班人收到 `report_oncall` 通知

#### Scenario: 去重

- **WHEN** 值班人同时具有审核权限
- **THEN** 不再重复发送普通举报通知

#### Scenario: 清除值班

- **WHEN** 管理员清空值班人
- **THEN** 后续举报恢复只通知审核成员
