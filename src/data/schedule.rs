//! 定时消息：预设时间与相对时间文案。

/// 预设：分钟数与文案。
pub const PRESETS: [(u32, &str); 4] = [
    (10, "10 分钟后"),
    (60, "1 小时后"),
    (24 * 60, "明天此时"),
    (3 * 24 * 60, "3 天后"),
];

/// 当前时间加上预设分钟数。
pub fn preset_time(now: u64, minutes: u32) -> i64 {
    now.saturating_add(u64::from(minutes) * 60) as i64
}

/// 相对当前时间的展示文案。
pub fn relative_label(send_at: i64, now: i64) -> String {
    let diff = send_at - now;
    if diff <= 0 {
        return "即将发送".to_string();
    }
    if diff < 3600 {
        format!("{} 分钟后", (diff + 59) / 60)
    } else if diff < 86_400 {
        format!("{} 小时后", (diff + 3599) / 3600)
    } else {
        format!("{} 天后", (diff + 86_399) / 86_400)
    }
}

#[cfg(test)]
mod tests {
    use super::{preset_time, relative_label, PRESETS};

    #[test]
    fn presets_cover_expected_delays() {
        assert_eq!(preset_time(1_000, PRESETS[0].0), 1_600);
        assert_eq!(PRESETS[1].1, "1 小时后");
        assert_eq!(PRESETS[2].0, 1_440);
        assert_eq!(PRESETS[3].0, 4_320);
    }

    #[test]
    fn relative_labels_round_up() {
        assert_eq!(relative_label(100, 100), "即将发送");
        assert_eq!(relative_label(101, 100), "1 分钟后");
        assert_eq!(relative_label(3_700, 100), "1 小时后");
        assert_eq!(relative_label(90_000, 100), "2 天后");
    }
}
