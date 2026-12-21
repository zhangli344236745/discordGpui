# commercial-client-resilience Specification

## Purpose

提升客户端到可发布水平：提供可分发的安装产物，缓存最近会话与频道树以支持断网浏览，
用指数退避与事件游标实现可靠重连与状态恢复，在多设备之间保持未读、草稿与书签一致，
并以冷启动、频道切换与千条消息滚动等可度量指标守住性能预算。

## Requirements

### Requirement: 可安装发布

客户端 SHALL 提供可分发的安装包或可执行产物，首次启动 MUST 可完成登录与主界面，无需开发者命令。

#### Scenario: 安装启动

- **WHEN** 用户安装后首次打开
- **THEN** 出现登录页并可正常登录

#### Scenario: 升级

- **WHEN** 升级到新版本
- **THEN** 旧配置与会话按兼容策略迁移

### Requirement: 离线缓存

客户端 SHALL 缓存最近会话、频道树与消息，断网时 MUST 可查看缓存内容并明确显示离线状态。

#### Scenario: 断网浏览

- **WHEN** 网络断开
- **THEN** 最近会话仍可阅读，输入被阻止或标记为待发送

#### Scenario: 恢复联网

- **WHEN** 网络恢复
- **THEN** 客户端自动同步缺失内容

### Requirement: 弱网重连

客户端 SHALL 对 REST 与 Gateway 使用指数退避重连，恢复后 MUST 通过游标补齐事件，不重复消息。

#### Scenario: 断线补偿

- **WHEN** 断线 30 秒后恢复
- **THEN** 事件按序补齐且无重复

#### Scenario: 长时间断线

- **WHEN** 超过补偿窗口
- **THEN** 客户端提示重新同步并重建状态

### Requirement: 多设备一致性

同一账号多端登录时 SHALL 同步未读、草稿、书签与设置。一端操作 MUST 在另一端可见。

#### Scenario: 多端书签

- **WHEN** 一端保存书签
- **THEN** 另一端收到更新并展示

#### Scenario: 多端退出

- **WHEN** 一端退出账号
- **THEN** 其他端按会话策略处理并显示登录页

### Requirement: 性能预算

客户端 SHALL 满足基本性能预算：冷启动 ≤ 3 秒、频道切换 ≤ 300ms、千条消息滚动不卡顿。回归 MUST 用脚本验证。

#### Scenario: 冷启动

- **WHEN** 启动到可交互
- **THEN** 常规机器耗时不超过 3 秒

#### Scenario: 大会话滚动

- **WHEN** 打开千条消息频道
- **THEN** 滚动保持流畅，无内存持续增长

### Requirement: 会话浏览位置恢复

客户端 SHALL 在切换会话前记住当前浏览位置，并在切回或重启后恢复；存在未读消息时 MUST 优先展示未读分隔线，且用户随时可以回到最新。浏览位置 MUST 按账号隔离并尽量以 0600 权限保存。

#### Scenario: 恢复历史位置

- **WHEN** 用户在长频道往上翻到历史消息后切到其它频道，再切回
- **THEN** 列表回到之前顶部的消息附近，而不是直接跳到最新

#### Scenario: 重启后恢复

- **WHEN** 用户关闭客户端并重新启动，再次进入上次浏览过的频道
- **THEN** 仍恢复到上次的位置，不依赖本次运行的临时状态

#### Scenario: 有未读时优先未读

- **WHEN** 被切回的会话存在未读消息
- **THEN** 定位到未读分隔线，旧的历史位置不覆盖未读提示

#### Scenario: 回到最新

- **WHEN** 当前停在历史位置且没有未读
- **THEN** 右下角显示「回到最新」，点击后滚到底部并清除记忆

#### Scenario: 滚到底清除

- **WHEN** 用户手动滚动到消息底部，或点击回到最新
- **THEN** 该会话的历史位置记忆被清除并写回磁盘，下次打开直接显示最新

#### Scenario: 消息被删除

- **WHEN** 记住的消息已删除或不在当前分页
- **THEN** 安全回退到底部，不报错

#### Scenario: 账号隔离与权限

- **WHEN** 同一台机器上不同账号或不同 session 文件运行
- **THEN** 各自使用独立的浏览位置文件；Unix 下文件权限为 0600

#### Scenario: 文件损坏

- **WHEN** 浏览位置文件无法读取或 JSON 损坏
- **THEN** 视为没有记忆继续启动，聊天功能不受影响

### Requirement: 浏览位置可见与清理

客户端 SHALL 在数据与存储设置中展示浏览位置文件与已记忆会话数，并允许用户清除全部浏览位置。

#### Scenario: 查看浏览位置

- **WHEN** 用户打开设置 → 数据与存储
- **THEN** 看到浏览位置文件路径和「已记忆 N 个会话」，离线模式显示「仅在线模式保存」

#### Scenario: 清除浏览位置

- **WHEN** 用户点击「清除浏览位置」
- **THEN** 内存与磁盘文件被清空，「最近一次操作」显示结果，当前会话的「回到最新」浮标消失

#### Scenario: 文件不存在

- **WHEN** 浏览位置文件已经被手动删除
- **THEN** 清除操作仍成功并提示已清空，不报错

#### Scenario: 隐私说明

- **WHEN** 用户查看该分组
- **THEN** 说明文字明确只保存消息 id，不保存消息正文

### Requirement: 网络波动不清除登录态

客户端 SHALL 只在收到明确的鉴权失败（401/403）时清除本地会话；网络错误、超时、解码错误与 5xx MUST NOT 删除 session 文件或跳回登录页。

#### Scenario: 后端重启

- **WHEN** 服务端短暂重启导致 Gateway 刷新 token 请求连接失败
- **THEN** 客户端保留 refresh token 与会话文件，提示实时连接暂不可用

#### Scenario: 断网

- **WHEN** 设备离线时 Gateway 触发刷新
- **THEN** 不登出，恢复网络后仍可用原账号继续

#### Scenario: 令牌真的失效

- **WHEN** 刷新返回 401 或 403
- **THEN** 清空会话并回到登录页

#### Scenario: 5xx

- **WHEN** 刷新返回 500/502 等服务器错误
- **THEN** 视为暂时故障，不删除本地会话

### Requirement: Gateway 自动退避重连

客户端 SHALL 在 Gateway 刷新 token 因网络/服务端临时故障失败时自动退避重试，并在恢复后重建实时连接，且不得清除登录态。

#### Scenario: 首次失败

- **WHEN** 刷新失败（非 401/403）
- **THEN** 2 秒后自动重试，顶部提示「实时连接暂不可用，2 秒后重试」

#### Scenario: 连续失败

- **WHEN** 重试仍失败
- **THEN** 按 4/8/16/30 秒递增，之后固定 30 秒，不重叠发起请求

#### Scenario: 恢复

- **WHEN** 服务端恢复且刷新成功
- **THEN** 重建 Gateway 并接收实时事件；退避计数归零

#### Scenario: 鉴权失败

- **WHEN** 刷新返回 401/403
- **THEN** 停止重试并回到登录页

#### Scenario: 登出

- **WHEN** 用户主动登出时仍有重试排程
- **THEN** 清除计数；任务醒来后不再请求

### Requirement: 可配置的 macOS 发布打包

发布脚本 SHALL 默认生成带真实音视频的 `.app` 与 zip，并允许通过环境变量关闭语音、关闭 strip、生成 DMG 或使用正式签名；打包完成 MUST 报告产物体积。

#### Scenario: 默认打包

- **WHEN** 运行 `scripts/release-macos.sh`
- **THEN** 使用 `voice-livekit` 构建，输出 `.app` 与带架构/voice 后缀的 zip，并打印体积

#### Scenario: 无语音包

- **WHEN** 设置 `VOICE=0`
- **THEN** 使用普通 release 构建，产物明显更小，语音入口按无 feature 逻辑运行

#### Scenario: DMG

- **WHEN** 设置 `DMG=1`
- **THEN** 额外生成压缩 DMG 并报告体积

#### Scenario: 正式签名

- **WHEN** 设置 `SIGN_IDENTITY` 为 Developer ID
- **THEN** 使用 hardened runtime + timestamp 签名；默认使用 ad-hoc

#### Scenario: webrtc 缓存缺失

- **WHEN** 语音构建缺少预编译 libwebrtc 且未设置 `AUTO_DOWNLOAD=1`
- **THEN** 脚本给出缓存路径与下载提示并退出，不产出无语音的“假语音包”

### Requirement: 偏好导出与导入

客户端 SHALL 允许用户把界面偏好（主题、通知、音量、显示选项）导出为 JSON，并从 JSON 导入；导入 MUST 只覆盖文件中存在的字段。

#### Scenario: 导出

- **WHEN** 用户点击「导出偏好」并选择路径
- **THEN** 生成包含 version、主题、通知、音量、显示选项的 JSON，并提示保存路径

#### Scenario: 导入

- **WHEN** 用户选择包含 `theme=light` 与 `input_volume=80` 的 JSON
- **THEN** 立即切换浅色主题并把输入音量设为 80，其它未提供字段保持不变

#### Scenario: 部分字段

- **WHEN** 导入文件只有 `notification_sound=false`
- **THEN** 只关闭提示音，不重置主题、音量等其它设置

#### Scenario: 音量越界

- **WHEN** 文件中的音量为 120
- **THEN** 导入后 clamp 到 100

#### Scenario: 非法文件

- **WHEN** 用户选择非 JSON 或损坏文件
- **THEN** 显示错误提示，现有设置不被修改

#### Scenario: 隐私范围

- **WHEN** 用户导出偏好
- **THEN** 文件不包含消息、频道、好友、令牌或服务器内容

### Requirement: 偏好自动保存与恢复

客户端 SHALL 按账号自动保存主题、通知、音量与显示偏好，并在下次启动时恢复；导入偏好后 MUST 自动持久化。

#### Scenario: 修改后重启

- **WHEN** 用户切换到浅色主题、把输出音量调到 70
- **THEN** 关闭并重新启动客户端后仍是浅色主题、音量 70

#### Scenario: 导入后持久化

- **WHEN** 用户导入一份 `notification_sound=false` 的偏好
- **THEN** 当前生效，且后续重启仍保持关闭提示音

#### Scenario: 账号隔离

- **WHEN** 同一台机器切换不同账号
- **THEN** 各自读取自己的 `preferences-<用户 id>.json`，互不覆盖

#### Scenario: 首次启动

- **WHEN** 偏好文件不存在
- **THEN** 使用默认值，不报错；用户第一次修改后才写文件

#### Scenario: 文件损坏

- **WHEN** 偏好 JSON 无法解析
- **THEN** 视为没有偏好继续启动，现有默认值不被破坏

### Requirement: 客户端图片缓存上限

客户端图片缓存 MUST 有固定容量上限，超出后按加载顺序淘汰，避免长会话内存持续增长。

#### Scenario: 超出容量

- **WHEN** 缓存条目超过 256
- **THEN** 最早加载的图片被淘汰，新图片仍可显示

#### Scenario: 重复写入

- **WHEN** 同一 URL 再次加载成功
- **THEN** 覆盖原值且不重复增加淘汰队列

#### Scenario: 读取兼容

- **WHEN** 表情、贴纸、GIF、附件预览读取缓存
- **THEN** 命中时返回同一渲染图，未命中时触发异步加载

### Requirement: 图片预览缓存统计与清空

客户端 SHALL 在数据与存储设置页显示图片预览缓存数量，并允许一键清空。

#### Scenario: 查看缓存数量

- **WHEN** 用户打开「数据与存储」
- **THEN** 「图片缓存」分区显示当前已缓存图片数量与上限 256

#### Scenario: 清空缓存

- **WHEN** 用户点击「清空图片缓存」
- **THEN** 已缓存渲染图与加载中集合被清空，数量变为 0，并提示已清空图片缓存；后续需要的图片按正常流程重新加载

#### Scenario: 空缓存

- **WHEN** 缓存本就为空时点击清空
- **THEN** 不报错并提示图片缓存已为空
