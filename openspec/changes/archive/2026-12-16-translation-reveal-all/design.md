# Design

- 展开：遍历 `messages` / `dm_messages` / `group_messages`，为有译文的消息插入翻译键。
- 收起：清空 `revealed_translations`。
- 两者均为本次运行状态，不写入快照。
- 新消息不在展开集合中，保持隐藏原文。
