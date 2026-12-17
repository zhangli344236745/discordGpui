//! 语音输入灵敏度与语音活动判定。
//!
//! 输入电平与麦克风测试使用同一套 0–100 电平；灵敏度越高，门限越低，
//! 越轻的声音也会被判定为语音。

/// 把 0–100 灵敏度线性映射为 0–100 电平门限（3–35）。
pub fn threshold(sensitivity: u8) -> u8 {
    let sensitivity = u32::from(sensitivity.min(100));
    (35 - (32 * sensitivity + 50) / 100) as u8
}

/// 当前电平是否达到灵敏度门限。
pub fn is_voice_active(level: u8, sensitivity: u8) -> bool {
    level >= threshold(sensitivity)
}

#[cfg(test)]
mod tests {
    use super::{is_voice_active, threshold};

    #[test]
    fn sensitivity_maps_to_threshold() {
        assert_eq!(threshold(0), 35);
        assert_eq!(threshold(50), 19);
        assert_eq!(threshold(100), 3);
        assert_eq!(threshold(200), 3);
    }

    #[test]
    fn higher_sensitivity_detects_softer_input() {
        assert!(!is_voice_active(10, 0));
        assert!(!is_voice_active(10, 50));
        assert!(is_voice_active(20, 50));
        assert!(is_voice_active(10, 100));
        assert!(!is_voice_active(2, 100));
    }
}
