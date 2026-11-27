# Spec Delta

## ADDED Requirements

### Requirement: 分片上传与进度

客户端 SHALL 以分片方式上传附件并展示真实字节进度；服务端 MUST 按 offset 追加、校验总大小后
才让附件可用。

#### Scenario: 分片上传

- **WHEN** 客户端把 3MB 文件按 256KB 分片提交
- **THEN** 每片成功后进度递增，complete 后附件可下载且大小一致

#### Scenario: 偏移错误

- **WHEN** offset 与服务端已接收字节不一致
- **THEN** 返回 400，不写入

#### Scenario: 未完成

- **WHEN** 分片未全部到达就请求下载
- **THEN** 返回 404

#### Scenario: 重置重试

- **WHEN** 重新从 offset=0 上传同一任务
- **THEN** 服务端截断旧分片并重新计数

### Requirement: 取消上传

用户 SHALL 能在上传过程中取消；客户端 MUST 停止发送并调用删除接口清理服务端分片。

#### Scenario: 取消

- **WHEN** 用户点击某个上传任务的「取消」
- **THEN** 网络线程在下一分片边界停止、删除分片，消息标记发送失败

#### Scenario: 已完成取消

- **WHEN** 对已完成的附件调用取消
- **THEN** 返回 409，不删除文件

#### Scenario: 进度面板

- **WHEN** 上传进行中
- **THEN** 输入区上方显示每个文件的进度条、百分比与取消按钮；结束后自动收起
