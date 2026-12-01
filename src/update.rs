//! 自动更新下载、校验与 macOS 安装。

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

pub fn release_platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

pub fn release_arch() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" if cfg!(target_os = "macos") => "arm64",
        other => other,
    }
}

pub fn download_and_install(
    url: &str,
    expected_sha: &str,
    version: &str,
) -> Result<String, String> {
    if !cfg!(target_os = "macos") {
        return Err("当前平台请手动下载更新".into());
    }
    let extension = if url.ends_with(".dmg") {
        "dmg"
    } else if url.ends_with(".zip") {
        "zip"
    } else {
        return Err("更新包格式不受支持".into());
    };
    let path = std::env::temp_dir().join(format!("dgpui-update-{version}.{extension}"));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let response = ureq::get(url).call().map_err(|error| format!("下载失败：{error}"))?;
    let mut reader = response.into_reader();
    let mut file = std::fs::File::create(&path).map_err(|error| format!("写入失败：{error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = reader.read(&mut buffer).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        file.write_all(&buffer[..read]).map_err(|error| error.to_string())?;
    }
    drop(file);
    let digest = format!("{:x}", hasher.finalize());
    if !expected_sha.is_empty() && !digest.eq_ignore_ascii_case(expected_sha) {
        let _ = std::fs::remove_file(&path);
        return Err("更新包校验失败（sha256 不匹配）".into());
    }
    let result = if extension == "dmg" {
        install_dmg(&path)
    } else {
        install_zip(&path)
    };
    let _ = std::fs::remove_file(&path);
    result
}

fn current_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    if bundle.extension().and_then(|value| value.to_str()) == Some("app") {
        Some(bundle.to_path_buf())
    } else {
        None
    }
}

fn install_dmg(path: &Path) -> Result<String, String> {
    let mount = std::env::temp_dir().join(format!("dgpui-update-mount-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&mount);
    let status = std::process::Command::new("hdiutil")
        .args([
            "attach",
            path.to_str().unwrap_or_default(),
            "-nobrowse",
            "-quiet",
            "-mountpoint",
            mount.to_str().unwrap_or_default(),
        ])
        .status()
        .map_err(|error| format!("挂载失败：{error}"))?;
    if !status.success() {
        return Err("挂载 DMG 失败".into());
    }
    let source = find_app(&mount);
    let result = match (source, current_bundle()) {
        (Some(source), Some(target)) => replace_bundle(&source, &target),
        _ => Err("找不到当前应用或更新包中的 .app".into()),
    };
    let _ = std::process::Command::new("hdiutil")
        .args(["detach", mount.to_str().unwrap_or_default(), "-quiet"])
        .status();
    let _ = std::fs::remove_dir_all(&mount);
    result
}

fn install_zip(path: &Path) -> Result<String, String> {
    let dir = std::env::temp_dir().join(format!("dgpui-update-zip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let status = std::process::Command::new("ditto")
        .args([
            "-x",
            "-k",
            path.to_str().unwrap_or_default(),
            dir.to_str().unwrap_or_default(),
        ])
        .status()
        .map_err(|error| format!("解压失败：{error}"))?;
    if !status.success() {
        return Err("解压 ZIP 失败".into());
    }
    let source = find_app(&dir);
    let result = match (source, current_bundle()) {
        (Some(source), Some(target)) => replace_bundle(&source, &target),
        _ => Err("找不到当前应用或更新包中的 .app".into()),
    };
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn find_app(root: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) == Some("app") {
            return Some(path);
        }
    }
    None
}

fn replace_bundle(source: &Path, target: &Path) -> Result<String, String> {
    if target.extension().and_then(|value| value.to_str()) != Some("app") {
        return Err("目标不是 .app 包".into());
    }
    let backup = target.with_extension("app.old");
    let _ = std::fs::remove_dir_all(&backup);
    if target.exists() {
        std::fs::rename(target, &backup).map_err(|error| format!("备份旧版本失败：{error}"))?;
    }
    let status = std::process::Command::new("ditto")
        .args([
            source.to_str().unwrap_or_default(),
            target.to_str().unwrap_or_default(),
        ])
        .status()
        .map_err(|error| format!("复制新版本失败：{error}"))?;
    if !status.success() {
        if target.exists() {
            let _ = std::fs::remove_dir_all(target);
        }
        let _ = std::fs::rename(&backup, target);
        return Err("复制新版本失败，已回滚".into());
    }
    let _ = std::fs::remove_dir_all(&backup);
    Ok("已安装更新，请重启客户端".into())
}
