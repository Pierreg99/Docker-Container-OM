//! Fixed native diagnostics only. No untrusted executable; fixed private mount diagnostic only.
use std::io;
use crate::host::ProbeOutcome;

pub fn single_id_map(input: &str, host_id: u32) -> bool {
    let mut fields = input.split_whitespace();
    fields.next().and_then(|v| v.parse::<u32>().ok()) == Some(0)
        && fields.next().and_then(|v| v.parse::<u32>().ok()) == Some(host_id)
        && fields.next().and_then(|v| v.parse::<u32>().ok()) == Some(1)
        && fields.next().is_none()
}
pub fn restricted_status(input: &str) -> bool {
    let value = |key: &str| input.lines().find_map(|line| line.strip_prefix(key)).map(str::trim);
    value("NoNewPrivs:") == Some("1")
        && ["CapEff:", "CapPrm:", "CapInh:"].into_iter().all(|key| {
            value(key).and_then(|v| u64::from_str_radix(v, 16).ok()) == Some(0)
        })
}
#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::{fs, os::raw::{c_int,c_ulong}, process::Command};
    const NEWUSER: c_int = 0x10000000;
    const NEWNS: c_int = 0x00020000;
    const NEWPID: c_int = 0x20000000;
    #[repr(C)] struct CapHeader { version: u32, pid: c_int }
    #[repr(C)] #[derive(Clone, Copy)] struct CapData { effective: u32, permitted: u32, inheritable: u32 }
    unsafe extern "C" {
        fn unshare(flags: c_int) -> c_int;
        fn getuid() -> u32;
        fn geteuid() -> u32;
        fn getgid() -> u32;
        fn getegid() -> u32;
        fn prctl(option: c_int, ...) -> c_int;
        fn capset(header: *mut CapHeader, data: *const CapData) -> c_int;
    }
    fn ns(name: &str) -> io::Result<std::path::PathBuf> { fs::read_link(format!("/proc/self/ns/{name}")) }
    fn ids() -> io::Result<Vec<std::path::PathBuf>> { ["user","mnt","pid"].iter().map(|name| ns(name)).collect() }
    fn denied(e: &io::Error) -> bool { matches!(e.raw_os_error(), Some(1|13|22|28|38|87)) }
    fn unavailable(stage: &str, e: io::Error) -> io::Result<ProbeOutcome> {
        if denied(&e) { eprintln!("native mapping probe unavailable at {stage}: {e}"); Ok(ProbeOutcome::Unavailable) } else { Err(e) }
    }
    pub fn parent() -> io::Result<ProbeOutcome> {
        let before = ids()?;
        let status = Command::new(std::env::current_exe()?).arg("--internal-mapped-probe").env_clear().status()?;
        if before != ids()? { return Err(io::Error::other("outer parent identities changed")); }
        match status.code() {
            Some(0) => Ok(ProbeOutcome::Changed),
            Some(77) => Ok(ProbeOutcome::Unavailable),
            _ => Err(io::Error::other("mapped probe failed")),
        }
    }
    /// Only the dedicated single-threaded diagnostic process calls this.
    pub fn mapped() -> io::Result<ProbeOutcome> {
        let (uid,gid,euid,egid) = unsafe { (getuid(),getgid(),geteuid(),getegid()) };
        if uid == 0 || uid != euid || gid != egid {
            eprintln!("requires ordinary non-root caller with matching real/effective IDs");
            return Ok(ProbeOutcome::Unavailable);
        }
        let before = ids()?;
        // SAFETY: Linux ABI; no pointers. This process is disposable.
        if unsafe { unshare(NEWUSER) } != 0 { return unavailable("unshare-user",io::Error::last_os_error()); }
        for (path, data) in [
            ("/proc/self/setgroups", "deny\n".to_owned()),
            ("/proc/self/uid_map", format!("0 {uid} 1\n")),
            ("/proc/self/gid_map", format!("0 {gid} 1\n")),
        ] {
            if let Err(e) = fs::write(path, data) { return unavailable(path,e); }
        }
        if !single_id_map(&fs::read_to_string("/proc/self/uid_map")?, uid)
            || !single_id_map(&fs::read_to_string("/proc/self/gid_map")?, gid)
            || fs::read_to_string("/proc/self/setgroups")?.trim() != "deny"
            || unsafe { getuid() != 0 || getgid() != 0 } || ns("user")? == before[0] {
            return Err(io::Error::other("mapping verification failed"));
        }
        if unsafe { unshare(NEWNS | NEWPID) } != 0 { return unavailable("unshare-mount-pid",io::Error::last_os_error()); }
        if ns("mnt")? == before[1] || ns("pid")? != before[2] {
            return Err(io::Error::other("mount/PID namespace handshake failed"));
        }
        if let Err(e)=crate::hardening::make_private(){return unavailable("private-mount-propagation",e);}
        let previous = before[2].to_str().ok_or_else(|| io::Error::other("invalid PID namespace identity"))?;
        let status = Command::new(std::env::current_exe()?).arg("--internal-pid-probe").arg(previous).env_clear().status()?;
        if !status.success() { return Err(io::Error::other("PID 1 privilege probe failed")); }
        if let Err(e)=crate::hardening::empty_root_probe(){return unavailable("empty-root-switch",e);}
        println!("MAPPED_IDS_AND_NAMESPACES: single UID/GID map, new mount namespace, child PID 1");
        Ok(ProbeOutcome::Changed)
    }
    pub fn pid_child(previous: &str) -> io::Result<ProbeOutcome> {
        if std::process::id() != 1 || ns("pid")?.to_str() == Some(previous) {
            return Err(io::Error::other("not PID 1 in a new namespace"));
        }
        // PR_SET_NO_NEW_PRIVS=38; Linux capability ABI v3, two words.
        // SAFETY: valid initialized structs and C ABI; affects only this process.
        if unsafe { prctl(38, 1 as c_ulong, 0 as c_ulong, 0 as c_ulong, 0 as c_ulong) } != 0 {
            return Err(io::Error::last_os_error());
        }
        crate::hardening::drop_bounding()?;
        let mut header = CapHeader { version: 0x20080522, pid: 0 };
        let caps = [CapData { effective:0,permitted:0,inheritable:0 };2];
        if unsafe { capset(&mut header, caps.as_ptr()) } != 0 { return Err(io::Error::last_os_error()); }
        if !restricted_status(&fs::read_to_string("/proc/self/status")?) {
            return Err(io::Error::other("privilege reduction not confirmed"));
        }
        println!("PID1_RESTRICTED: no_new_privs=1, effective/permitted/inheritable capabilities=0");
        Ok(ProbeOutcome::Changed)
    }
}
#[cfg(target_os = "linux")]
pub use linux::{parent as mapped_probe_process, mapped as mapped_probe_child, pid_child as pid_probe_child};
#[cfg(not(target_os = "linux"))]
pub fn mapped_probe_process() -> io::Result<ProbeOutcome> { Ok(ProbeOutcome::Unavailable) }
#[cfg(not(target_os = "linux"))]
pub fn mapped_probe_child() -> io::Result<ProbeOutcome> { Ok(ProbeOutcome::Unavailable) }
#[cfg(not(target_os = "linux"))]
pub fn pid_probe_child(_: &str) -> io::Result<ProbeOutcome> { Ok(ProbeOutcome::Unavailable) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn exact_map() { assert!(single_id_map(" 0 1000 1\n",1000)); }
    #[test] fn reject_wrong_map() { for v in ["0 1001 1","1 1000 1","0 1000 2","0 1000 1\n1 1001 1","0 1000"] { assert!(!single_id_map(v,1000)); } }
    #[test] fn restricted() { assert!(restricted_status("CapEff:\t0000\nCapPrm:\t0000\nCapInh:\t0000\nNoNewPrivs:\t1\n")); }
    #[test] fn reject_missing_privilege_evidence() { assert!(!restricted_status("NoNewPrivs: 1\nCapEff: 0\nCapPrm: 0")); }
    #[test] fn reject_remaining_capabilities() { assert!(!restricted_status("NoNewPrivs: 1\nCapEff: 1\nCapPrm: 0\nCapInh: 0")); }
}
