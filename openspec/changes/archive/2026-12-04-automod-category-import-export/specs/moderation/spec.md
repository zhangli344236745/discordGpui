# Spec Delta

## MODIFIED Requirements

### Requirement: 自动审核规则管理

系统 SHALL 支持自动审核规则的创建、启停、改动作、改触发条件、角色/频道/分类豁免、导入导出与删除。每条规则 MUST 属于一个服务器，动作限定为 `block` 或 `warn`，触发条件限定为 `keyword`、`link`、`mention_spam` 或 `rate`。关键词规则创建时关键词可为空；更新关键词为空 MUST 返回 400。链接规则 MUST 支持允许域名与单条链接上限；提及规则 MUST 支持提及人数阈值；频率规则 MUST 支持消息条数与时间窗；所有规则 MUST 支持最多 20 个角色、频道与分类豁免。变更后 MUST 广播对应 `AUTOMOD_RULE_*` 事件。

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

### Requirement: 自动审核分类豁免

自动审核 SHALL 支持按分类豁免规则。

#### Scenario: 分类豁免

- **WHEN** 规则豁免分类 A，消息在分类 A 下频道命中
- **THEN** 该规则跳过

#### Scenario: 分类外频道

- **WHEN** 消息在未豁免分类的频道命中
- **THEN** 规则正常拦截或警告

#### Scenario: 非法分类

- **WHEN** 提交不属于当前服务器的分类 id
- **THEN** 返回 400

### Requirement: 自动审核规则导入导出

管理员 SHALL 能导出规则 JSON 并导入到服务器。

#### Scenario: 导出

- **WHEN** 管理员导出规则
- **THEN** 返回版本、规则名称、触发条件、配置与关键词

#### Scenario: 导入

- **WHEN** 导入合法规则列表
- **THEN** 新规则创建并广播

#### Scenario: 重名跳过

- **WHEN** 导入的规则名已存在
- **THEN** 该条跳过，返回 skipped 计数

#### Scenario: 跨服引用

- **WHEN** 导入规则引用了目标服务器不存在的角色/频道/分类
- **THEN** 仅丢弃这些引用，其余配置导入

#### Scenario: 数量限制

- **WHEN** 一次导入超过 50 条
- **THEN** 返回 422
