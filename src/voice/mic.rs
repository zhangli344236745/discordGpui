//! 原生麦克风测试采集（AVAudioEngine）。
//!
//! 在应用进程内录音，使用应用自身的麦克风授权；输出 WAV，并回调实时电平。

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use async_channel::{Receiver, Sender};

#[repr(C)]
struct NativeMicHandle {
    engine: *mut c_void,
    file: *mut c_void,
}

type LevelCallback = extern "C" fn(c_int);

unsafe extern "C" {
    fn dgpu_mic_start(
        path: *const c_char,
        callback: LevelCallback,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut NativeMicHandle;
    fn dgpu_mic_stop(handle: *mut NativeMicHandle);
}

static LEVEL_TX: OnceLock<Mutex<Option<Sender<u8>>>> = OnceLock::new();

fn level_sender() -> &'static Mutex<Option<Sender<u8>>> {
    LEVEL_TX.get_or_init(|| Mutex::new(None))
}

fn clear_level_sender() {
    if let Ok(mut guard) = level_sender().lock() {
        *guard = None;
    }
}

extern "C" fn on_level(level: c_int) {
    let level = level.clamp(0, 100) as u8;
    if let Some(sender) = level_sender().lock().ok().and_then(|guard| guard.clone()) {
        let _ = sender.try_send(level);
    }
}

pub struct MicSession {
    handle: *mut NativeMicHandle,
}

unsafe impl Send for MicSession {}

impl MicSession {
    fn finish(&mut self) {
        if !self.handle.is_null() {
            clear_level_sender();
            unsafe { dgpu_mic_stop(self.handle) };
            self.handle = std::ptr::null_mut();
        }
    }

    pub fn stop(mut self) {
        self.finish();
    }
}

impl Drop for MicSession {
    fn drop(&mut self) {
        self.finish();
    }
}

/// 启动原生麦克风采集，返回会话与电平通道。
pub fn start(path: &Path) -> Result<(MicSession, Receiver<u8>), String> {
    clear_level_sender();
    let (sender, receiver) = async_channel::bounded(64);
    if let Ok(mut guard) = level_sender().lock() {
        *guard = Some(sender);
    }
    let path = CString::new(path.to_string_lossy().as_bytes())
        .map_err(|_| "输出路径包含非法字符".to_string())?;
    let mut err = [0i8; 256];
    let handle = unsafe { dgpu_mic_start(path.as_ptr(), on_level, err.as_mut_ptr(), err.len()) };
    if handle.is_null() {
        clear_level_sender();
        let message = unsafe { CStr::from_ptr(err.as_ptr()) }
            .to_string_lossy()
            .to_string();
        return Err(if message.is_empty() {
            "麦克风启动失败".into()
        } else {
            message
        });
    }
    Ok((MicSession { handle }, receiver))
}
