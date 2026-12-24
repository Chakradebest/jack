//! Opens apps by name, from the shortcuts in the Start menu.

use std::path::PathBuf;

/// Every shortcut in the Start menu: its name and its file.
fn shortcuts() -> Vec<(String, PathBuf)> {
    let menus = ["ProgramData", "APPDATA"]
        .iter()
        .filter_map(std::env::var_os);
    let mut folders: Vec<PathBuf> = menus
        .map(|f| PathBuf::from(f).join(r"Microsoft\Windows\Start Menu\Programs"))
        .collect();
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for file in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = file.path();
            if path.is_dir() {
                folders.push(path);
            } else if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
            {
                if let Some(name) = path.file_stem().and_then(|n| n.to_str()) {
                    found.push((name.to_string(), path.clone()));
                }
            }
        }
    }
    found
}

/// Opens the app with this name and says what it is really called. `None` if there is no
/// such app, or if it could be several.
pub fn open_app(name: &str) -> Option<String> {
    let all = shortcuts();
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    let (name, file) = &all[super::super::best_match(name, &names)?];
    std::process::Command::new("explorer.exe")
        .arg(file)
        .spawn()
        .ok()?;
    Some(name.clone())
}
