//! Puts the chosen icon everywhere Windows shows one: the taskbar, and the shortcuts in the
//! Start menu, on the desktop and pinned to the taskbar. Each of them keeps its own.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use windows::core::{Interface, Result, HSTRING};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGM_READWRITE,
};
use windows::Win32::UI::Shell::{
    IShellLinkW, SHChangeNotify, ShellLink, SHCNE_UPDATEITEM, SHCNF_PATHW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, SendMessageW, HICON, ICON_BIG, LR_DEFAULTCOLOR,
    WM_SETICON,
};

/// The icon on the taskbar button of a window. `png` is the picture.
pub fn on_taskbar(window: HWND, png: &[u8]) {
    // SAFETY: Windows copies the picture into its own icon, and gives back the old one.
    unsafe {
        let Ok(icon) = CreateIconFromResourceEx(png, true, 0x0003_0000, 64, 64, LR_DEFAULTCOLOR)
        else {
            return;
        };
        let (big, icon) = (WPARAM(ICON_BIG as usize), LPARAM(icon.0 as isize));
        let old = SendMessageW(window, WM_SETICON, Some(big), Some(icon));
        if old.0 != 0 {
            let _ = DestroyIcon(HICON(old.0 as _));
        }
    }
}

/// An .ico file holding one 256 by 256 PNG picture.
fn ico(png: &[u8]) -> Vec<u8> {
    let mut file = vec![0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
    file.extend((png.len() as u32).to_le_bytes());
    file.extend(22u32.to_le_bytes());
    file.extend(png);
    file
}

/// Gives Jack's own shortcuts the icon. `folder` is where the icon file is kept.
pub fn on_shortcuts(folder: &Path, png: &[u8]) -> std::io::Result<()> {
    // Windows remembers icons by file name, so every look needs its own name.
    let mut hash = DefaultHasher::new();
    png.hash(&mut hash);
    let icon = folder.join(format!("icon-{:016x}.ico", hash.finish()));
    if icon.is_file() {
        return Ok(()); // already worn
    }
    let old = std::fs::read_dir(folder)?.flatten().map(|f| f.path());
    let old: Vec<PathBuf> = old
        .filter(|p| {
            p.extension().is_some_and(|e| e == "ico")
                && p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("icon-"))
        })
        .collect();
    std::fs::write(&icon, ico(png))?;
    let roaming = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let home = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_default();
    for place in [
        roaming.join("Microsoft/Windows/Start Menu/Programs/Jack.lnk"),
        roaming.join("Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar/Jack.lnk"),
        home.join("Desktop/Jack.lnk"),
    ] {
        if place.is_file() {
            let _ = on_shortcut(&place, &icon);
        }
    }
    for file in old {
        let _ = std::fs::remove_file(file);
    }
    Ok(())
}

fn on_shortcut(shortcut: &Path, icon: &Path) -> Result<()> {
    let program = std::env::current_exe().unwrap_or_default();
    let path = HSTRING::from(shortcut);
    // SAFETY: ordinary Windows calls on this thread, which is Jack's own.
    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = (|| {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let file: IPersistFile = link.cast()?;
            file.Load(&path, STGM_READWRITE)?;
            // Only ever touch a shortcut to this very program.
            let mut target = [0u16; 1024];
            link.GetPath(&mut target, std::ptr::null_mut(), 0)?;
            let end = target.iter().position(|c| *c == 0).unwrap_or(0);
            if !String::from_utf16_lossy(&target[..end])
                .eq_ignore_ascii_case(&program.to_string_lossy())
            {
                return Ok(());
            }
            link.SetIconLocation(&HSTRING::from(icon), 0)?;
            file.Save(&path, true)?;
            SHChangeNotify(
                SHCNE_UPDATEITEM,
                SHCNF_PATHW,
                Some(path.as_ptr() as _),
                None,
            );
            Ok(())
        })();
        if started {
            CoUninitialize();
        }
        result
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_icon_file_points_at_its_picture() {
        let file = super::ico(b"PNG!");
        assert_eq!(&file[14..18], 4u32.to_le_bytes());
        assert_eq!(&file[file[18] as usize..], b"PNG!");
    }
}
