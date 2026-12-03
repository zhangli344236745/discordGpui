# Spec Delta

## ADDED Requirements

### Requirement: 定时消息附件

定时消息 SHALL 支持附件；创建时 MUST 校验附件归属，投递后附件 MUST 出现在消息中。

#### Scenario: 带附件创建

- **WHEN** 用户附带 1 个文件并创建定时消息
- **THEN** 任务保存附件 ID，消息输入框与附件草稿清空

#### Scenario: 到点投递

- **WHEN** 带附件的定时消息到期
- **THEN** 通过正常发送路径发送，消息附件包含该文件

#### Scenario: 附件不属于作者

- **WHEN** 提交他人的附件 ID
- **THEN** 返回 400，不创建任务

#### Scenario: 已发送附件

- **WHEN** 附件已经绑定到其他消息
- **THEN** 返回 400

#### Scenario: 上传失败

- **WHEN** 创建前附件上传失败
- **THEN** 保留草稿并提示错误

#### Scenario: 只有附件

- **WHEN** 用户不输入文本但附带文件
- **THEN** 允许创建定时消息
