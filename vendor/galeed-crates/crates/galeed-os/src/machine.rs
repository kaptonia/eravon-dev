use std::path::{Path, PathBuf};

pub const APP_DIR: &str = crate::places::DIR;

pub const POINTER: &str = crate::places::POINTER;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Pointer,
    Default,
}

#[derive(Debug)]
pub enum Unread {
    NoHome,
    PointerShape(PathBuf),
    Pointer(PathBuf, std::io::Error),
}

pub fn pointer_dir(user_home: &Path) -> PathBuf {
    crate::app_data_dir(user_home)
}

pub fn read_pointer(bytes: &[u8]) -> Option<PathBuf> {
    let s = std::str::from_utf8(bytes).ok()?;
    let line = s.strip_suffix('\n')?;
    if line.is_empty() || line.contains('\n') || line.contains('\r') || !Path::new(line).is_absolute() {
        return None;
    }
    Some(PathBuf::from(line))
}

pub fn of(user_home: &Path) -> Result<(PathBuf, Layer), Unread> {
    let ptr = pointer_dir(user_home).join(POINTER);
    match std::fs::read(&ptr) {
        Ok(bytes) => return read_pointer(&bytes).map(|p| (p, Layer::Pointer)).ok_or(Unread::PointerShape(ptr)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(Unread::Pointer(ptr, e)),
    }
    Ok((crate::app_data_dir(user_home).join(APP_DIR), Layer::Default))
}

pub fn here() -> Result<(PathBuf, Layer), Unread> {
    of(&crate::user_home().ok_or(Unread::NoHome)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("galeed-os-machine-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        d
    }

    #[test]
    fn the_machine_directory_is_read_level_by_level() {
        let u = scratch("levels");
        assert_eq!(of(&u).expect("default").1, Layer::Default);
        assert_eq!(of(&u).expect("default").0, crate::app_data_dir(&u).join(APP_DIR));
        let earlier = ["Library", "Application Support", "GALEED"].iter().fold(u.clone(), |p, s| p.join(s));
        std::fs::create_dir_all(&earlier).expect("an earlier version's folder");
        assert_eq!(of(&u).expect("default"), (crate::app_data_dir(&u).join(APP_DIR), Layer::Default), "not read");
        let there = u.join("elsewhere");
        std::fs::create_dir_all(pointer_dir(&u)).expect("pointer dir");
        std::fs::write(pointer_dir(&u).join(POINTER), format!("{}\n", there.display())).expect("pointer");
        assert_eq!(of(&u).expect("pointer"), (there, Layer::Pointer));
        for bad in [&b"relative\n"[..], b"/no/newline", b"/two\n/lines\n", b"\n", b"\xff\n"] {
            std::fs::write(pointer_dir(&u).join(POINTER), bad).expect("bad pointer");
            assert!(matches!(of(&u), Err(Unread::PointerShape(_))), "{bad:?}");
        }
        let _ = std::fs::remove_dir_all(&u);
    }
}
