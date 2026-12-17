//! 系统提示音：消息提示与来电铃声（macOS 用 afplay 播放系统音效）。
//!
//! 不引入音频依赖：`afplay` 是 macOS 自带命令，播放系统 aiff 即可满足提示音需求。
//! 非 macOS 平台退化为空操作；测试环境（无音频设备）也不会阻塞调用方。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 消息提示音（短促）。
pub fn play_message(volume: f32) {
    throttle_then(|| play_file("/System/Library/Sounds/Tink.aiff", volume));
}

/// 通话来电铃声：循环播放直到 `CallRing` 被丢弃。
pub struct CallRing {
    stop: Arc<AtomicBool>,
}

impl CallRing {
    pub fn start(volume: f32) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        #[cfg(target_os = "macos")]
        {
            let flag = stop.clone();
            std::thread::Builder::new()
                .name("dgpui-call-ring".into())
                .spawn(move || {
                    while !flag.load(Ordering::Relaxed) {
                        play_file("/System/Library/Sounds/Glass.aiff", volume);
                        // 播放完稍作停顿，避免连续叠音
                        for _ in 0..15 {
                            if flag.load(Ordering::Relaxed) {
                                return;
                            }
                            std::thread::sleep(Duration::from_millis(100));
                        }
                    }
                })
                .ok();
        }
        Self { stop }
    }
}

impl Drop for CallRing {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn throttle_then(action: impl FnOnce()) {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default();
    let previous = LAST.load(Ordering::Relaxed);
    if now.saturating_sub(previous) < 800 {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    action();
}

fn clamp_volume(volume: u8) -> u8 {
    volume.min(100)
}

/// 音板实际音量：本机静音时为 0，否则按输出音量 × 音板音量百分比计算。
pub fn mixed_volume(output: u8, soundboard: u8, muted: bool) -> u8 {
    if muted {
        0
    } else {
        ((clamp_volume(output) as u16 * clamp_volume(soundboard) as u16) / 100) as u8
    }
}

#[cfg(target_os = "macos")]
fn audio_command_with_volume(path: &std::path::Path, volume: u8) -> std::process::Command {
    let mut command = std::process::Command::new("/usr/bin/afplay");
    command
        .arg(path)
        .arg("-v")
        .arg(format!("{:.2}", clamp_volume(volume) as f32 / 100.0));
    command
}

#[cfg(not(target_os = "macos"))]
fn audio_command_with_volume(path: &std::path::Path, volume: u8) -> std::process::Command {
    let mut command = std::process::Command::new("ffplay");
    command
        .args([
            "-nodisp",
            "-autoexit",
            "-loglevel",
            "quiet",
            "-volume",
            &clamp_volume(volume).to_string(),
        ])
        .arg(path);
    command
}

fn audio_command(path: &std::path::Path) -> std::process::Command {
    audio_command_with_volume(path, 100)
}

/// 可控远端播放：可停止当前播放子进程。
pub struct PlaybackHandle {
    stop: Arc<AtomicBool>,
    child: Arc<std::sync::Mutex<Option<std::process::Child>>>,
}

impl PlaybackHandle {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Ok(mut guard) = self.child.lock()
            && let Some(mut child) = guard.take()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for PlaybackHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// 语音消息支持的播放速度档位。
pub const VOICE_RATES: [f32; 4] = [0.5, 1.0, 1.5, 2.0];

/// 速度按钮文案：整数显示 `1×`，其余显示 `1.5×`。
pub fn rate_label(rate: f32) -> String {
    if (rate.fract()).abs() < 0.001 {
        format!("{rate:.0}×")
    } else {
        format!("{rate:.1}×")
    }
}

/// ffplay 变速滤镜；1× 不追加滤镜。
pub fn rate_filter(rate: f32) -> Option<String> {
    if (rate - 1.0).abs() < 0.001 {
        None
    } else {
        Some(format!("atempo={rate:.2}"))
    }
}

/// 下一步速度档位（循环）。
pub fn next_rate(rate: f32) -> f32 {
    let index = VOICE_RATES
        .iter()
        .position(|value| (value - rate).abs() < 0.001)
        .unwrap_or(1);
    VOICE_RATES[(index + 1) % VOICE_RATES.len()]
}

/// 语音播放缓存路径：同一 URL 复用同一个临时文件。
pub fn cached_voice_path(url: &str) -> Option<std::path::PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut hasher);
    let path = std::env::temp_dir().join(format!("dgpui-voice-{:016x}.audio", hasher.finish()));
    path.exists().then_some(path)
}

fn voice_cache_path(url: &str) -> std::path::PathBuf {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut hasher);
    std::env::temp_dir().join(format!("dgpui-voice-{:016x}.audio", hasher.finish()))
}

/// 精确裁剪参数：`-ss` 放在 `-i` 之后，ffmpeg 会解码到目标时间点，
/// 避免按关键帧定位造成的偏移。输出 Opus 以控制临时文件体积。
pub fn precise_trim_args(source: &str, start_ms: u32, target: &str) -> Vec<String> {
    vec![
        "-y".into(),
        "-loglevel".into(),
        "quiet".into(),
        "-i".into(),
        source.into(),
        "-ss".into(),
        format!("{:.3}", start_ms as f64 / 1000.0),
        "-vn".into(),
        "-c:a".into(),
        "libopus".into(),
        "-b:a".into(),
        "96k".into(),
        target.into(),
    ]
}

pub fn play_remote_controlled(
    url: String,
    start_ms: u32,
    rate: f32,
    volume: u8,
) -> PlaybackHandle {
    let stop = Arc::new(AtomicBool::new(false));
    let child = Arc::new(std::sync::Mutex::new(None));
    let flag = stop.clone();
    let slot = child.clone();
    std::thread::Builder::new()
        .name("dgpui-voice-play".into())
        .spawn(move || {
            use std::io::Read;
            if flag.load(Ordering::Relaxed) {
                return;
            }
            let path = cached_voice_path(&url).unwrap_or_else(|| {
                let Ok(response) = ureq::get(&url).call() else {
                    return std::path::PathBuf::new();
                };
                let mut data = Vec::new();
                if response.into_reader().read_to_end(&mut data).is_err()
                    || data.is_empty()
                    || flag.load(Ordering::Relaxed)
                {
                    return std::path::PathBuf::new();
                }
                let path = voice_cache_path(&url);
                if std::fs::write(&path, &data).is_err() {
                    return std::path::PathBuf::new();
                }
                path
            });
            if path.as_os_str().is_empty() || flag.load(Ordering::Relaxed) {
                return;
            }
            let mut source = path.clone();
            let mut temp_clip: Option<std::path::PathBuf> = None;
            if start_ms > 0 && !flag.load(Ordering::Relaxed) {
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                url.hash(&mut hasher);
                start_ms.hash(&mut hasher);
                let target = std::env::temp_dir().join(format!(
                    "dgpui-seek-{:016x}-{start_ms}.ogg",
                    hasher.finish()
                ));
                let status = std::process::Command::new("ffmpeg")
                    .args(precise_trim_args(
                        &path.to_string_lossy(),
                        start_ms,
                        &target.to_string_lossy(),
                    ))
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
                if status.is_ok_and(|status| status.success()) && target.exists() {
                    source = target.clone();
                    temp_clip = Some(target);
                }
            }
            let mut command = std::process::Command::new("ffplay");
            command.args(["-nodisp", "-autoexit", "-loglevel", "quiet"]);
            command.args(["-volume", &clamp_volume(volume).to_string()]);
            if temp_clip.is_none() && start_ms > 0 {
                command
                    .args(["-ss", &format!("{:.2}", start_ms as f64 / 1000.0)]);
            }
            if let Some(filter) = rate_filter(rate) {
                command.args(["-af", &filter]);
            }
            command.arg(&source);
            if let Ok(process) = command
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
            {
                if let Ok(mut guard) = slot.lock() {
                    *guard = Some(process);
                }
                if let Ok(mut guard) = slot.lock()
                    && let Some(child) = guard.as_mut()
                {
                    let _ = child.wait();
                }
                if let Ok(mut guard) = slot.lock() {
                    guard.take();
                }
                if let Some(target) = temp_clip {
                    let _ = std::fs::remove_file(target);
                }
            }
        })
        .ok();
    PlaybackHandle { stop, child }
}

/// 播放本地音频文件（录音预览）。
pub fn play_local(path: std::path::PathBuf) {
    std::thread::Builder::new()
        .name("dgpui-voice-preview".into())
        .spawn(move || {
            let _ = audio_command(&path)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        })
        .ok();
}

/// 下载并播放远端音频（音板）；非 macOS 为空操作。
pub fn play_remote(url: String, volume: u8) {
    std::thread::Builder::new()
        .name("dgpui-soundboard".into())
        .spawn(move || {
            use std::io::Read;
            let Ok(response) = ureq::get(&url).call() else {
                return;
            };
            let mut data = Vec::new();
            if response.into_reader().read_to_end(&mut data).is_err() || data.is_empty() {
                return;
            }
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_millis())
                .unwrap_or_default();
            let path = std::env::temp_dir().join(format!("dgpui-sound-{stamp}.audio"));
            if std::fs::write(&path, &data).is_err() {
                return;
            }
            let _ = audio_command_with_volume(&path, volume)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            let _ = std::fs::remove_file(path);
        })
        .ok();
}

#[cfg(target_os = "macos")]
fn play_file(path: &'static str, volume: f32) {
    let volume = volume.clamp(0.0, 1.0);
    let volume_arg = format!("{volume:.2}");
    std::thread::Builder::new()
        .name("dgpui-sound".into())
        .spawn(move || {
            let _ = std::process::Command::new("/usr/bin/afplay")
                .arg(path)
                .arg("-v")
                .arg(volume_arg)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        })
        .ok();
}

#[cfg(not(target_os = "macos"))]
fn play_file(_path: &str, _volume: f32) {}

#[cfg(test)]
mod tests {
    use super::{next_rate, rate_filter, rate_label, voice_cache_path};

    #[test]
    fn volume_is_clamped_to_percent_range() {
        assert_eq!(super::clamp_volume(0), 0);
        assert_eq!(super::clamp_volume(80), 80);
        assert_eq!(super::clamp_volume(240), 100);
    }

    #[test]
    fn soundboard_volume_mixes_output_and_mute() {
        assert_eq!(super::mixed_volume(80, 50, false), 40);
        assert_eq!(super::mixed_volume(100, 100, false), 100);
        assert_eq!(super::mixed_volume(80, 50, true), 0);
        assert_eq!(super::mixed_volume(200, 200, false), 100);
    }

    #[test]
    fn rate_filter_skips_normal_speed() {
        assert_eq!(rate_filter(1.0), None);
        assert_eq!(rate_filter(0.5).as_deref(), Some("atempo=0.50"));
        assert_eq!(rate_filter(2.0).as_deref(), Some("atempo=2.00"));
    }

    #[test]
    fn rate_label_formats_integer_and_decimal() {
        assert_eq!(rate_label(1.0), "1×");
        assert_eq!(rate_label(1.5), "1.5×");
        assert_eq!(rate_label(0.5), "0.5×");
    }

    #[test]
    fn voice_cache_path_is_stable_per_url() {
        assert_eq!(voice_cache_path("http://a/voice.ogg"), voice_cache_path("http://a/voice.ogg"));
        assert_ne!(voice_cache_path("http://a/voice.ogg"), voice_cache_path("http://b/voice.ogg"));
    }

    #[test]
    fn rate_cycles_through_supported_values() {
        assert_eq!(next_rate(0.5), 1.0);
        assert_eq!(next_rate(1.0), 1.5);
        assert_eq!(next_rate(1.5), 2.0);
        assert_eq!(next_rate(2.0), 0.5);
    }

    #[test]
    fn precise_trim_seeks_after_input() {
        use super::precise_trim_args;

        let args = precise_trim_args("voice.ogg", 1234, "clip.ogg");
        let input = args.iter().position(|item| item == "-i").unwrap();
        let seek = args.iter().position(|item| item == "-ss").unwrap();
        assert!(seek > input);
        assert!(args.contains(&"1.234".to_string()));
        assert!(args.contains(&"libopus".to_string()));
    }
}
