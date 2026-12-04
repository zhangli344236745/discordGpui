# Spec Delta

## MODIFIED Requirements

### Requirement: 自动审核规则管理

系统 SHALL 支持自动审核规则的创建、启停、改动作、改触发条件与删除。每条规则 MUST 属于一个服务器，动作限定为 `block` 或 `warn`，触发条件限定为 `keyword`、`link` 或 `mention_spam`。关键词规则创建时关键词可为空，便于先建规则再补充；更新关键词为空 MUST 返回 400。链接规则 MUST 支持允许域名与单条链接上限；提及规则 MUST 支持提及人数阈值。变更后 MUST 广播对应 `AUTOMOD_RULE_*` 事件。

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

### Requirement: 链接与提及刷屏规则

自动审核 SHALL 支持链接过滤与提及刷屏判定，并复用 `block` / `warn` 动作。

#### Scenario: 外链不在白名单

- **WHEN** 链接规则的允许域名只含 `example.com`，消息包含 `https://evil.net/x`
- **THEN** 规则命中，按动作拦截或警告

#### Scenario: 子域名放行

- **WHEN** 消息链接域名为 `sub.example.com`，白名单含 `example.com`
- **THEN** 规则不命中

#### Scenario: 链接数量超限

- **WHEN** 链接规则 `max_links=2`，消息包含 3 个链接
- **THEN** 规则命中并记录链接数量

#### Scenario: 提及刷屏

- **WHEN** 提及规则 `mention_limit=3`，消息提及 3 人
- **THEN** 规则命中并记录提及次数

#### Scenario: 未达阈值

- **WHEN** 消息提及人数低于阈值且链接合法
- **THEN** 规则不命中
