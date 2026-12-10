//! 聊天记录导出：默认文件名与离线快照。
//!
//! 在线导出的数据由服务端生成；离线/演示模式使用客户端已加载的消息，
//! 结构与服务端保持同样的顶层字段，便于后续工具复用。

use crate::data::{AuditEntry, Message};

/// 默认导出文件名：`dgpui-<类型>-<会话名>-<unix秒>.json`。
pub fn default_filename(kind: &str, name: &str, stamp: u64) -> String {
    let safe: String = name
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || matches!(ch, '-' | '_') {
                ch
            } else {
                '-'
            }
        })
        .take(40)
        .collect();
    let safe = safe.trim_matches('-');
    let safe = if safe.is_empty() { "chat" } else { safe };
    format!("dgpui-{kind}-{safe}-{stamp}.json")
}


/// 把审计日志导出为 CSV（带 BOM，字段全量引号转义）。
pub fn audit_csv(entries: &[&AuditEntry]) -> String {
    fn escape(value: &str) -> String {
        format!(
            "\"{}\"",
            value.replace('"', "\"\"").replace(['\n', '\r'], " ")
        )
    }
    let mut out = String::from("\u{feff}序号,类别,操作者,操作,详情,时间\n");
    for entry in entries {
        out.push_str(&format!(
            "{},{},{},{},{},{}\n",
            entry.seq,
            escape(entry.kind.label()),
            escape(&entry.actor),
            escape(&entry.action),
            escape(&entry.detail),
            escape(&entry.created_at),
        ));
    }
    out
}

/// 离线快照：包含顶层元信息与客户端消息列表。
pub fn local_snapshot(kind: &str, name: &str, stamp: u64, messages: &[Message]) -> serde_json::Value {
    serde_json::json!({
        "export_version": 1,
        "kind": kind,
        "offline": true,
        "exported_at": stamp,
        "target": { "name": name },
        "message_count": messages.len(),
        "messages": messages,
    })
}

#[cfg(test)]
mod tests {
    use super::{default_filename, local_snapshot};

    #[test]
    fn filename_sanitizes_and_truncates() {
        assert_eq!(
            default_filename("channel", "闲聊 / 公告", 1700000000),
            "dgpui-channel-闲聊---公告-1700000000.json"
        );
        assert_eq!(
            default_filename("dm", "", 42),
            "dgpui-dm-chat-42.json"
        );
        let long = "很长的会话名字".repeat(20);
        let name = default_filename("group", &long, 1);
        assert!(name.starts_with("dgpui-group-"));
        assert!(name.ends_with("-1.json"));
    }

    #[test]
    fn local_snapshot_marks_offline_and_counts() {
        let snapshot = local_snapshot("channel", "大厅", 7, &[]);
        assert_eq!(snapshot["offline"], true);
        assert_eq!(snapshot["export_version"], 1);
        assert_eq!(snapshot["message_count"], 0);
        assert_eq!(snapshot["target"]["name"], "大厅");
    }
}

#[cfg(test)]
mod audit_csv_tests {
    use super::audit_csv;
    use crate::data::{AuditEntry, AuditKind};

    #[test]
    fn escapes_csv_fields() {
        let mut entry = AuditEntry::new(7, AuditKind::Role, "a\"b", "改,名", "第一行\n第二行");
        entry.created_at = "2026-12-10T09:51:00Z".into();
        let csv = audit_csv(&[&entry]);
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.contains("\"a\"\"b\""));
        assert!(csv.contains("\"改,名\""));
        assert!(csv.contains("\"第一行 第二行\""));
        assert!(csv.contains("\"2026-12-10T09:51:00Z\""));
        assert_eq!(csv.lines().count(), 2);
    }
}
