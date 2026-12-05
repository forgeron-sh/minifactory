use std::ffi::OsStr;
use std::path::PathBuf;

use super::*;

#[test]
fn the_data_directory_follows_xdg_then_home() {
    let xdg = Some(OsStr::new("/xdg"));
    let home = Some(OsStr::new("/home/me"));
    assert_eq!(
        data_location(Platform::Unix, xdg, home, None),
        Some(PathBuf::from("/xdg/minifactory"))
    );
    assert_eq!(
        data_location(Platform::Unix, Some(OsStr::new("relative")), home, None),
        Some(PathBuf::from("/home/me/.local/share/minifactory"))
    );
    assert_eq!(data_location(Platform::Unix, None, None, None), None);
    assert_eq!(data_location(Platform::Windows, None, None, None), None);
}
