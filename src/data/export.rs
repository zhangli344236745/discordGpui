//! 聊天记录导出：默认文件名与离线快照。
//!
//! 在线导出的数据由服务端生成；离线/演示模式使用客户端已加载的消息，
//! 结构与服务端保持同样的顶层字段，便于后续工具复用。

use crate::data::{AuditEntry, Bookmark, CallRecord, Message, VoiceHistoryRecord};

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

fn csv_escape(value: &str) -> String {
    let flat = value.replace(['\n', '\r'], " ");
    if flat.contains([',', '"']) {
        format!("\"{}\"", flat.replace('"', "\"\""))
    } else {
        flat
    }
}

/// 通话记录 CSV。
pub fn call_history_csv(records: &[CallRecord]) -> String {
    let mut csv = String::from("friend,kind,type,incoming,outcome,duration_seconds,at\n");
    for record in records {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            csv_escape(&record.friend),
            csv_escape(if record.kind.is_empty() { "dm" } else { &record.kind }),
            if record.video { "video" } else { "voice" },
            if record.incoming { "yes" } else { "no" },
            csv_escape(&record.outcome),
            record.duration_secs,
            record.at
        ));
    }
    csv
}

/// 语音频道记录 CSV。
pub fn voice_history_csv(records: &[&VoiceHistoryRecord]) -> String {
    let mut csv = String::from("server,channel,joined_at,duration_seconds\n");
    for record in records {
        csv.push_str(&format!(
            "{},{},{},{}\n",
            csv_escape(&record.server),
            csv_escape(&record.channel),
            record.joined_at,
            record.duration_secs
        ));
    }
    csv
}

/// 消息书签 CSV。
pub fn bookmarks_csv(bookmarks: &[Bookmark]) -> String {
    let mut csv = String::from("server,channel,author,text,target_kind,saved_minutes_ago,time\n");
    for bookmark in bookmarks {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            csv_escape(&bookmark.server),
            csv_escape(&bookmark.channel),
            csv_escape(&bookmark.author),
            csv_escape(&bookmark.text),
            csv_escape(&bookmark.target_kind),
            bookmark.saved_minutes_ago,
            csv_escape(&bookmark.time)
        ));
    }
    csv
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


#[cfg(test)]
mod history_csv_tests {
    use super::{call_history_csv, voice_history_csv};
    use crate::data::{CallRecord, VoiceHistoryRecord};

    #[test]
    fn call_history_csv_has_header_and_rows() {
        let records = vec![CallRecord {
            friend: "阿岚".into(),
            color: 0,
            video: false,
            incoming: true,
            outcome: "missed".into(),
            at: 1_800_000_000,
            kind: "group".into(),
            duration_secs: 0,
            group_id: Some("g1".into()),
        }];
        let csv = call_history_csv(&records);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "friend,kind,type,incoming,outcome,duration_seconds,at"
        );
        assert_eq!(lines[1], "阿岚,group,voice,yes,missed,0,1800000000");
    }

    #[test]
    fn voice_history_csv_escapes_fields() {
        let record = VoiceHistoryRecord {
            server: "开发,社区".into(),
            channel: "闲聊".into(),
            joined_at: 1_800_000_000,
            duration_secs: 120,
        };
        let csv = voice_history_csv(&[&record]);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(lines[0], "server,channel,joined_at,duration_seconds");
        assert_eq!(lines[1], "\"开发,社区\",闲聊,1800000000,120");
    }
}


#[cfg(test)]
mod bookmark_csv_tests {
    use super::bookmarks_csv;
    use crate::data::Bookmark;

    #[test]
    fn bookmarks_csv_escapes_and_has_header() {
        let bookmark = Bookmark::new(
            false,
            "开发,社区",
            "闲聊",
            "阿岚",
            0,
            "第一行\n第二行",
            "10:00",
            5,
        );
        let csv = bookmarks_csv(&[bookmark]);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "server,channel,author,text,target_kind,saved_minutes_ago,time"
        );
        assert_eq!(
            lines[1],
            "\"开发,社区\",闲聊,阿岚,第一行 第二行,channel,5,10:00"
        );
    }
}
