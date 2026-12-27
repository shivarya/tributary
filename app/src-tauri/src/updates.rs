//! In-app updates: GitHub's `latest.json` → download the signed package → checkpoint every
//! download → install → restart into the new version.

use std::sync::atomic::Ordering;

use prism_core::manager::Core;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::commands::CmdResult;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current: String,
    pub notes: Option<String>,
    /// `false` where the app can't replace itself (deb/rpm, portable): offer the website instead.
    pub can_install: bool,
}

/// Only installs the updater can replace in place: the per-user setup (NSIS), the macOS app
/// and the AppImage. MSI (per-machine) would get a second, per-user copy, deb/rpm belong to the
/// package manager and the portable zip must stay portable — those get the website instead.
fn can_self_update() -> bool {
    use tauri::utils::config::BundleType;
    // Microsoft Store installs are updated by the Store.
    if crate::packaged::is_packaged() {
        return false;
    }
    let portable = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join("portable.txt").exists()))
        .unwrap_or(false);
    if portable {
        return false;
    }
    match tauri::utils::platform::bundle_type() {
        Some(BundleType::Nsis | BundleType::App) => true,
        Some(BundleType::AppImage) => std::env::var_os("APPIMAGE").is_some(),
        _ => false,
    }
}

/// Translated by the update banner (`UpdateBanner.tsx`).
const READ_ONLY: &str = "Tributary runs from a place where it can't be replaced. Move it to the Applications folder, open it from there and update again.";

/// The same for a Tributary that already is in Applications: macOS still runs it from a read-only
/// copy while it carries the mark of a downloaded file (#450).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const QUARANTINED: &str = "macOS runs Tributary from a read-only copy, although it is in the Applications folder. Quit Tributary, run this in Terminal, then open Tributary and update again: xattr -dr com.apple.quarantine /Applications/Tributary.app";

/// What to say when Tributary can't replace itself on a Mac.
fn read_only() -> &'static str {
    if cfg!(target_os = "macos") && std::path::Path::new("/Applications/Tributary.app").exists() {
        QUARANTINED
    } else {
        READ_ONLY
    }
}

/// Why an update couldn't be put in place: "Read-only file system" (Tributary opened from the disk
/// image or from Downloads) gets words that help.
#[cfg_attr(windows, allow(dead_code))]
fn install_error(e: &str) -> String {
    if e.contains("os error 30") || e.contains("Read-only file system") {
        return read_only().into();
    }
    format!("Install failed: {e}")
}

/// Where the updater looks for `latest.json` (tauri.conf.json); its host decides whether the
/// bypass list applies.
const UPDATE_ENDPOINT: &str =
    "https://github.com/shivarya/tributary/releases/latest/download/latest.json";

/// The updater, through the proxy set in Settings › Proxy (#381). Without one it keeps its
/// own behaviour: the system proxy.
fn updater(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, String> {
    let mut builder = app.updater_builder();
    if let Some(core) = app.try_state::<Core>()
        && let Some(proxy) = core.proxy_url_for(UPDATE_ENDPOINT)
    {
        match url::Url::parse(&proxy) {
            Ok(url) => builder = builder.proxy(url),
            Err(e) => tracing::warn!("update check: proxy ignored: {e}"),
        }
    }
    builder.build().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> CmdResult<Option<UpdateInfo>> {
    // The Store installs updates itself: never offer a download from GitHub there.
    if crate::packaged::is_packaged() {
        return Ok(None);
    }
    let update = updater(&app)?.check().await.map_err(|e| {
        tracing::info!("update check failed: {e}");
        e.to_string()
    })?;
    Ok(update.map(|u| UpdateInfo {
        version: u.version.clone(),
        current: u.current_version.clone(),
        notes: u.body.clone(),
        can_install: can_self_update(),
    }))
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> CmdResult<()> {
    if !can_self_update() {
        return Err("This installation is updated by your package manager or by hand.".into());
    }
    // macOS runs an app opened right from Downloads from a read-only copy (App Translocation):
    // nothing can be replaced there, so don't download the update first.
    if std::env::current_exe().is_ok_and(|p| p.to_string_lossy().contains("/AppTranslocation/")) {
        return Err(read_only().into());
    }
    let update = updater(&app)?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Tributary is up to date.")?;
    tracing::info!("downloading update {}", update.version);
    let mut received = 0u64;
    let bytes = update
        .download(
            |chunk, total| {
                received += chunk as u64;
                let _ = app.emit("update-progress", (received, total));
            },
            || {},
        )
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    install_and_restart(&app, update, bytes).await
}

/// Windows: the installer replaces the running app and exits it, so everything is saved
/// first (and the app restarts itself if the installer can't be started). macOS/Linux: the
/// bundle is replaced in place first, so a failure leaves the app fully working.
async fn install_and_restart(
    app: &AppHandle,
    update: tauri_plugin_updater::Update,
    bytes: Vec<u8>,
) -> CmdResult<()> {
    #[cfg(windows)]
    {
        shutdown_for_restart(app).await;
        tracing::info!("installing update {}", update.version);
        let dir = std::env::current_exe()
            .ok()
            .and_then(|e| Some(e.parent()?.to_path_buf()));
        // In Program Files only an administrator can replace the files.
        if let Some(dir) = dir.filter(|d| !can_write(d)) {
            match install_as_admin(&bytes, &dir) {
                Ok(()) => std::process::exit(0),
                Err(e) => tracing::error!("installing the update as administrator failed: {e}"),
            }
        } else if let Err(e) = update.install(bytes) {
            tracing::error!("installing the update failed: {e}");
        }
        restart_with_window(app);
    }
    #[cfg(not(windows))]
    {
        tracing::info!("installing update {}", update.version);
        update
            .install(bytes)
            .map_err(|e| install_error(&e.to_string()))?;
        #[cfg(target_os = "macos")]
        clear_quarantine().await;
        shutdown_for_restart(app).await;
        restart_with_window(app);
    }
}

/// Whether this user may put files into `dir`.
#[cfg(windows)]
fn can_write(dir: &std::path::Path) -> bool {
    let probe = dir.join(format!(".tributary-update-{}", std::process::id()));
    let made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if made {
        let _ = std::fs::remove_file(&probe);
    }
    made
}

/// The setup's arguments: as the updater's own (progress only, update, start the app again), and
/// the folder it has to go to. `/D` must be the last one and takes no quotes.
#[cfg(windows)]
fn admin_arguments(dir: &std::path::Path) -> std::ffi::OsString {
    let mut args = std::ffi::OsString::from("/P /UPDATE /R /D=");
    args.push(dir);
    args
}

/// Starts the setup in `bytes`, whose signature the updater has checked, after Windows asked for
/// an administrator. The file is held open so nothing can change it between the check and its
/// start.
#[cfg(windows)]
fn install_as_admin(bytes: &[u8], dir: &std::path::Path) -> std::io::Result<()> {
    use std::io::{Error, Read};
    use std::os::windows::{ffi::OsStrExt, fs::OpenOptionsExt};
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOW};
    const FILE_SHARE_READ: u32 = 1;

    let name = format!("tributary-update-{}-setup.exe", std::process::id());
    let setup = std::env::temp_dir().join(name);
    let _ = std::fs::remove_file(&setup);
    std::fs::write(&setup, bytes)?;
    let mut held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&setup)?;
    let mut written = Vec::with_capacity(bytes.len());
    held.read_to_end(&mut written)?;
    if written != bytes {
        return Err(Error::other("the setup was changed on disk"));
    }
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
    let (verb, file) = (wide("runas".as_ref()), wide(setup.as_os_str()));
    let args = wide(&admin_arguments(dir));
    // SAFETY: all strings end in 0 and live until the call returns.
    let started = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            args.as_ptr(),
            std::ptr::null(),
            SW_SHOW,
        )
    };
    if started as isize <= 32 {
        let error = Error::last_os_error();
        drop(held);
        let _ = std::fs::remove_file(&setup);
        return Err(error);
    }
    Ok(())
}

/// macOS: an update installed over an app that was downloaded by a browser could come out
/// quarantined, and Gatekeeper then refused to open it (#406). The user already allowed Tributary
/// and the updater has checked the update's signature, so its own bundle is let go, as other
/// Mac updaters do.
#[cfg(target_os = "macos")]
async fn clear_quarantine() {
    let Some(bundle) = std::env::current_exe().ok().and_then(|exe| {
        exe.ancestors()
            .find(|p| p.extension().is_some_and(|e| e == "app"))
            .map(std::path::Path::to_path_buf)
    }) else {
        return;
    };
    let done = tokio::process::Command::new("/usr/bin/xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(&bundle)
        .output()
        .await;
    match done {
        Ok(o) if o.status.success() => tracing::info!("the update can open right away"),
        Ok(o) => tracing::info!("xattr: {}", String::from_utf8_lossy(&o.stderr).trim()),
        Err(e) => tracing::warn!("xattr: {e}"),
    }
}

/// Starts the new version with its window open. The update was installed from the window, but a
/// restart passes on this run's arguments, and a Tributary that started at login has `--background`:
/// on a Mac the new version then came up with only its Dock icon. Done on the main thread, as
/// Tauri's own restart does (its tray icons must be dropped there).
fn restart_with_window(app: &AppHandle) -> ! {
    let mut env = app.env();
    env.args_os
        .retain(|a| a != "--background" && a != "--minimized");
    let handle = app.clone();
    let on_main = app.run_on_main_thread(move || {
        handle.cleanup_before_exit();
        tauri::process::restart(&env);
    });
    if on_main.is_err() {
        // No event loop to run it: Tauri's own restart, with the arguments as they are.
        app.restart();
    }
    loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

/// Checkpoint every download and remember what was running, so it continues after the restart.
async fn shutdown_for_restart(app: &AppHandle) {
    crate::QUITTING.store(true, Ordering::SeqCst);
    if let Some(core) = app.try_state::<Core>() {
        core.shutdown_for_restart().await;
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_folder_only_administrators_can_change_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        assert!(can_write(dir.path()));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        assert!(!can_write(&dir.path().join("missing")));
        let args = admin_arguments(std::path::Path::new(r"C:\Program Files\Tributary"));
        assert_eq!(args, r"/P /UPDATE /R /D=C:\Program Files\Tributary");
    }
}
