# commercial-identity Specification

## Purpose

建立商用级账号安全基线：真实邮件验证、找回密码、可选双因素认证、会话撤销与审计，使账号体系达到可对外运营标准。

## Requirements

### Requirement: 邮箱验证与找回密码

系统 SHALL 通过邮件发送验证码与重置链接，并要求用户在有效期完成操作。邮件服务 MUST 可配置，测试模式 MUST 可拦截输出。

#### Scenario: 注册验证

- **WHEN** 用户注册并提交验证码
- **THEN** 账号标记为已验证，重复验证幂等

#### Scenario: 重置密码

- **WHEN** 用户通过邮件链接设置新密码
- **THEN** 旧密码失效，全部会话撤销

### Requirement: 双因素认证

系统 SHALL 支持可选 TOTP 双因素认证。启用后未提供验证码 MUST 拒绝登录。

#### Scenario: 启用 2FA

- **WHEN** 用户绑定 TOTP 并下次登录
- **THEN** 缺少验证码时登录失败

#### Scenario: 恢复码

- **WHEN** 用户使用恢复码登录
- **THEN** 登录成功且该恢复码失效

### Requirement: 会话与令牌撤销

系统 SHALL 支持列出、撤销单个会话与撤销全部会话。密码修改 MUST 使其他会话失效。

#### Scenario: 撤销全部会话

- **WHEN** 用户触发全局退出
- **THEN** 所有 refresh token 失效，Gateway 连接关闭

#### Scenario: 单设备撤销

- **WHEN** 用户撤销某个设备会话
- **THEN** 该设备后续刷新失败，其他设备不受影响

### Requirement: 安全审计

系统 SHALL 记录登录成功/失败、密码修改、2FA 变更与会话撤销，并支持导出。日志 MUST 不包含明文密码或完整 token。

#### Scenario: 登录失败审计

- **WHEN** 密码错误
- **THEN** 生成安全审计记录，不记录密码

#### Scenario: 导出审计

- **WHEN** 管理员导出安全审计
- **THEN** 得到带时间、IP、设备与结果的结构化数据

### Requirement: 账号数据导出

客户端 SHALL 提供账号数据导出入口，调用服务端导出接口并把 JSON 保存到用户选择的位置。

#### Scenario: 在线导出

- **WHEN** 用户点击「导出我的数据」并选择保存路径
- **THEN** 文件写入服务端返回的资料/服务器/消息/附件数据，页面提示保存路径

#### Scenario: 取消保存

- **WHEN** 用户在保存对话框中取消
- **THEN** 不写文件，也不显示错误

#### Scenario: 离线

- **WHEN** 未登录或离线时点击导出
- **THEN** 提示离线无法导出，不发起请求

### Requirement: 自助删除账号

客户端 SHALL 在密码确认后调用删除账号接口；成功后 MUST 清除本地快照并退出登录，
失败 MUST 保留登录状态并提示原因。

#### Scenario: 成功删除

- **WHEN** 用户输入正确密码并确认删除
- **THEN** 账号被软删、会话失效，客户端清除快照并回到登录页

#### Scenario: 密码错误

- **WHEN** 密码不正确
- **THEN** 显示服务端错误，账号与登录状态不变

#### Scenario: 取消

- **WHEN** 用户点击取消或再次点击「删除账号」
- **THEN** 收起确认卡，不发送请求

### Requirement: 账号找回与邮箱验证入口

客户端 SHALL 提供忘记密码与邮箱验证入口，复用现有认证接口；重置成功后 MUST 回到登录，验证成功后 MUST 持久展示已验证状态。

#### Scenario: 请求重置码

- **WHEN** 用户在忘记密码页填写邮箱并点击发送
- **THEN** 调用 forgot 接口并提示已发送，不泄露邮箱是否存在

#### Scenario: 重置密码

- **WHEN** 用户输入有效重置码与至少 8 位新密码
- **THEN** 密码更新、旧会话失效，客户端回到登录并提示成功

#### Scenario: 无效重置码

- **WHEN** 重置码无效或过期
- **THEN** 显示服务端错误，保留输入供重试

#### Scenario: 邮箱未验证

- **WHEN** 账号邮箱未验证
- **THEN** 账户页显示未验证状态与「发送验证邮件」按钮

#### Scenario: 完成验证

- **WHEN** 用户输入有效验证码并验证
- **THEN** 状态变为已验证，后续首屏同步保持已验证

#### Scenario: 修改邮箱

- **WHEN** 用户保存新的邮箱地址
- **THEN** 本地邮箱验证状态立即变为未验证

### Requirement: 自定义状态过期

服务端 SHALL 支持为自定义状态设置自动清除时长。

#### Scenario: 设置时长

- **WHEN** 提交状态与非零时长
- **THEN** 保存 `expires_at = now + 时长`

#### Scenario: 永久

- **WHEN** 时长为 0
- **THEN** 不设置过期时间

#### Scenario: 超限

- **WHEN** 时长超过 10080 分钟或为负
- **THEN** 返回 422

#### Scenario: 清空状态

- **WHEN** 提交空状态
- **THEN** 同时清除过期时间

#### Scenario: 到期读取

- **WHEN** 状态已过期但尚未扫描
- **THEN** 资料/好友/成员/私信读取为空状态

#### Scenario: 扫描

- **WHEN** 扫描发现过期状态
- **THEN** 落库清除并通知本人与好友
