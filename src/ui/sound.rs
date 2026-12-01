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

/// 可控远端播放：可停止当前 afplay 子进程。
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

pub fn play_remote_controlled(url: String) -> PlaybackHandle {
    let stop = Arc::new(AtomicBool::new(false));
    let child = Arc::new(std::sync::Mutex::new(None));
    #[cfg(target_os = "macos")]
    {
        let flag = stop.clone();
        let slot = child.clone();
        std::thread::Builder::new()
            .name("dgpui-voice-play".into())
            .spawn(move || {
                use std::io::Read;
                if flag.load(Ordering::Relaxed) {
                    return;
                }
                let Ok(response) = ureq::get(&url).call() else {
                    return;
                };
                let mut data = Vec::new();
                if response.into_reader().read_to_end(&mut data).is_err()
                    || data.is_empty()
                    || flag.load(Ordering::Relaxed)
                {
                    return;
                }
                let stamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_millis())
                    .unwrap_or_default();
                let path = std::env::temp_dir().join(format!("dgpui-play-{stamp}.audio"));
                if std::fs::write(&path, &data).is_err() {
                    return;
                }
                if flag.load(Ordering::Relaxed) {
                    let _ = std::fs::remove_file(&path);
                    return;
                }
                match std::process::Command::new("/usr/bin/afplay")
                    .arg(&path)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                {
                    Ok(mut process) => {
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
                    }
                    Err(_) => {}
                }
                let _ = std::fs::remove_file(path);
            })
            .ok();
    }
    PlaybackHandle { stop, child }
}

/// 播放本地音频文件（录音预览）。
pub fn play_local(path: std::path::PathBuf) {
    #[cfg(target_os = "macos")]
    {
        std::thread::Builder::new()
            .name("dgpui-voice-preview".into())
            .spawn(move || {
                let _ = std::process::Command::new("/usr/bin/afplay")
                    .arg(&path)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
            })
            .ok();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
    }
}

/// 下载并播放远端音频（音板）；非 macOS 为空操作。
pub fn play_remote(url: String) {
    #[cfg(target_os = "macos")]
    {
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
                let _ = std::process::Command::new("/usr/bin/afplay")
                    .arg(&path)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
                let _ = std::fs::remove_file(path);
            })
            .ok();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = url;
    }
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
