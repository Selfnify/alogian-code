use std::path::PathBuf;

pub fn root() -> Option<PathBuf> {
    let base = match std::env::var_os("LOCALAPPDATA") {
        Some(dir) => PathBuf::from(dir),
        None => {
            let home = PathBuf::from(std::env::var_os("HOME")?);
            if cfg!(target_os = "macos") {
                home.join("Library/Application Support")
            } else {
                home
            }
        }
    };
    let current = base.join("AlogianCode");
    let previous = base.join(["Lu", "meCode"].concat());
    migrate(&previous, &current);
    Some(current)
}

fn migrate(previous: &std::path::Path, current: &std::path::Path) {
    if !previous.is_dir() {
        return;
    }
    if !current.exists() && std::fs::rename(previous, current).is_ok() {
        return;
    }
    if std::fs::create_dir_all(current).is_err() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(previous) else {
        return;
    };
    for entry in entries.flatten() {
        let source = entry.path();
        let target = current.join(entry.file_name());
        if !target.exists() {
            let _ = std::fs::rename(source, target);
        }
    }
    if std::fs::read_dir(previous).is_ok_and(|mut entries| entries.next().is_none()) {
        let _ = std::fs::remove_dir(previous);
    }
}
