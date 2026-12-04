# Spec Delta

## ADDED Requirements

### Requirement: 应用评分与评价

安装了应用的用户 SHALL 能提交 1–5 星评分与可选评价。

#### Scenario: 提交评分

- **WHEN** 已安装应用所在服务器的成员提交 5 星
- **THEN** 评分保存，返回平均分与评价数

#### Scenario: 更新评分

- **WHEN** 同一用户再次提交不同星级
- **THEN** 更新原评分，评价数不变

#### Scenario: 删除评分

- **WHEN** 用户删除自己的评分
- **THEN** 该评分从汇总中移除

#### Scenario: 非安装成员

- **WHEN** 未安装该应用服务器的用户提交评分
- **THEN** 返回 403

#### Scenario: 非法星级

- **WHEN** 提交 0 或 6 星
- **THEN** 返回 422

#### Scenario: 目录平均分

- **WHEN** 请求应用目录
- **THEN** 每个应用返回 `rating_average` 与 `rating_count`

#### Scenario: 评价列表

- **WHEN** 请求应用评价
- **THEN** 返回平均分、1–5 星分布、我的评分与最近评价
