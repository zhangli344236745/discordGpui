# Spec Delta

## ADDED Requirements

### Requirement: 论坛与发现页英文化

客户端 SHALL 在 English 下翻译论坛、话题、发现页与群组信息的主要界面。

#### Scenario: 论坛列表

- **WHEN** 显示帖子数、回帖数、相对时间、空状态
- **THEN** 使用英文文案与计数模板

#### Scenario: 发帖

- **WHEN** 打开发帖编辑器
- **THEN** 标题、正文、标签、发布按钮使用英文

#### Scenario: 帖子状态

- **WHEN** 帖子被锁定或置顶
- **THEN** Locked/Pin/Unlock 等使用英文

#### Scenario: 话题

- **WHEN** 打开话题面板
- **THEN** 标题、发送提示与空状态使用英文

#### Scenario: 发现页

- **WHEN** 显示推荐、筛选计数、成员数或加入按钮
- **THEN** 使用英文

#### Scenario: 预览

- **WHEN** 显示服务器详情、成员预览或频道试读
- **THEN** 界面标签使用英文，服务器/频道名保持原文

#### Scenario: 群组信息

- **WHEN** 打开群组信息或创建群组
- **THEN** 固定界面文案使用英文

#### Scenario: 未覆盖文案

- **WHEN** 字符串未收录
- **THEN** 回退中文，不影响功能
