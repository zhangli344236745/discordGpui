# Design

- SettingsSection / ServerSettingsSection 派生 Serialize/Deserialize。
- Snapshot 新增两个数组字段，serde default 兼容旧快照。
- 保存时直接克隆；恢复时读入并 truncate(4)。
