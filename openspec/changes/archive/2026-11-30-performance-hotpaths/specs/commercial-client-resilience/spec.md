# Spec Delta

## ADDED Requirements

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
