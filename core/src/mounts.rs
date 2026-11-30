use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    pub point: String,
    pub fstype: String,
    pub read_only: bool,
    pub quarantined: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Volume {
    Startup,
    External,
    DiskImage,
}

const READ_ONLY_DRIVES: [&str; 3] = ["msdos", "exfat", "ntfs"];

impl Mount {
    pub fn volume(&self) -> Volume {
        if !self.point.starts_with("/Volumes/") {
            Volume::Startup
        } else if self.quarantined || (self.read_only && !READ_ONLY_DRIVES.contains(&self.fstype.as_str())) {
            Volume::DiskImage
        } else {
            Volume::External
        }
    }
}

#[cfg(target_os = "macos")]
fn text(raw: &[libc::c_char]) -> String {
    let bytes: Vec<u8> = raw.iter().map(|&c| c as u8).collect();
    std::ffi::CStr::from_bytes_until_nul(&bytes).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(target_os = "macos")]
pub fn mount_of(path: &Path) -> Option<Mount> {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut info = std::mem::MaybeUninit::<libc::statfs>::zeroed();
    if unsafe { libc::statfs(name.as_ptr(), info.as_mut_ptr()) } != 0 {
        return None;
    }
    let info = unsafe { info.assume_init() };
    let flags = info.f_flags as libc::c_int;
    Some(Mount {
        point: text(&info.f_mntonname),
        fstype: text(&info.f_fstypename),
        read_only: flags & libc::MNT_RDONLY != 0,
        quarantined: flags & libc::MNT_QUARANTINE != 0,
    })
}

#[cfg(not(target_os = "macos"))]
pub fn mount_of(_path: &Path) -> Option<Mount> {
    None
}
