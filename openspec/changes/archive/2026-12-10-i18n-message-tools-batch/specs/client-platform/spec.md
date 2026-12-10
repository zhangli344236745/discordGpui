# Spec Delta

## ADDED Requirements

### Requirement: 消息工具与发现页国际化

客户端 SHALL 在英文界面下把消息工具、论坛与发现页的条件文案和动态模板显示为英文。

#### Scenario: 消息工具面板

- **WHEN** 英文界面打开定时消息、转发、收件箱、话题或编辑历史
- **THEN** 标题、空状态、计数与提示均为英文

#### Scenario: 论坛条件文案

- **WHEN** 英文界面展示空论坛、置顶/锁定状态或无正文帖子
- **THEN** 使用英文文案

#### Scenario: 发现页

- **WHEN** 英文界面切换分类或查看服务器详情
- **THEN** 分类 Chip、加载状态、加入状态与规则标题均为英文

#### Scenario: 筛选值

- **WHEN** 英文界面选择分类
- **THEN** 仅显示文案变化，内部筛选值仍匹配原分类

#### Scenario: 中文界面

- **WHEN** 语言为简体中文
- **THEN** 保持原有中文文案

#### Scenario: 回归

- **WHEN** 运行 cargo test
- **THEN** 静态直出守卫与既有测试通过
