//! Descriptor-relative directory resolution; not a mount or root switch.
use std::{fs::File,io};
pub fn validate_relative(path: &str) -> io::Result<()> {
    if path.is_empty() || path.len()>4096 || path.contains('\0') ||
        path.split('/').any(|p| p.is_empty() || p=="." || p=="..") {
        return Err(io::Error::new(io::ErrorKind::InvalidInput,"expected safe relative components"));
    }
    Ok(())
}
#[cfg(all(target_os="linux",target_arch="x86_64"))]
pub fn open_beneath(anchor: &File,path: &str) -> io::Result<File> {
    use std::{ffi::CString,os::{fd::{AsRawFd,FromRawFd},raw::c_long}};
    validate_relative(path)?;
    if !anchor.metadata()?.is_dir() { return Err(io::Error::new(io::ErrorKind::InvalidInput,"anchor must be directory")); }
    let path=CString::new(path).map_err(|_|io::ErrorKind::InvalidInput)?;
    #[repr(C)] struct OpenHow { flags:u64,mode:u64,resolve:u64 }
    // x86_64 Linux UAPI: O_PATH|O_DIRECTORY|O_CLOEXEC;
    // RESOLVE_NO_XDEV|NO_MAGICLINKS|NO_SYMLINKS|BENEATH.
    let how=OpenHow{flags:0o10000000|0o200000|0o2000000,mode:0,resolve:0x0f};
    unsafe extern "C" { fn syscall(number:c_long, ...)->c_long; }
    // SAFETY: openat2 ABI for x86_64 Linux, valid pointers for synchronous syscall.
    let fd=unsafe{syscall(437 as c_long,anchor.as_raw_fd(),path.as_ptr(),&how as *const OpenHow,std::mem::size_of::<OpenHow>())};
    if fd<0 { return Err(io::Error::last_os_error()); }
    // SAFETY: successful syscall returns a fresh owned file descriptor.
    Ok(unsafe{File::from_raw_fd(fd as i32)})
}
#[cfg(not(all(target_os="linux",target_arch="x86_64")))]
pub fn open_beneath(_: &File,path:&str)->io::Result<File>{
    validate_relative(path)?;
    Err(io::Error::new(io::ErrorKind::Unsupported,"openat2 backend not implemented on this platform"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_relative() { assert!(validate_relative("root/bin").is_ok()); }
    #[test] fn reject_escape() { for p in ["","/","/root","..","a/../b","./a","a//b","a/","a\0b"]{ assert!(validate_relative(p).is_err()); } }
    #[cfg(all(target_os="linux",target_arch="x86_64"))]
    #[test] fn native_openat2_directory_and_symlink_rejection() {
        use std::{fs,os::unix::fs::symlink,time::{SystemTime,UNIX_EPOCH}};
        let base=std::env::temp_dir().join(format!("omega-rootfs-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&base).unwrap();
        struct Cleanup(std::path::PathBuf); impl Drop for Cleanup { fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);} }
        let _cleanup=Cleanup(base.clone());
        fs::create_dir(base.join("real")).unwrap();
        symlink("real",base.join("link")).unwrap();
        symlink("/",base.join("escape")).unwrap();
        let anchor=File::open(&base).unwrap();
        assert!(open_beneath(&anchor,"real").unwrap().metadata().unwrap().is_dir());
        assert_eq!(open_beneath(&anchor,"link").unwrap_err().raw_os_error(),Some(40));
        assert_eq!(open_beneath(&anchor,"escape").unwrap_err().raw_os_error(),Some(40));
        assert!(open_beneath(&anchor,"../").is_err());
    }
}
