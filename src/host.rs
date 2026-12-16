//! Read-only host diagnostics and a fixed, disposable namespace probe.
use std::io;

pub fn unified_cgroup(input: &str) -> Option<&str> {
    let mut paths = input.lines().filter_map(|line| line.strip_prefix("0::"));
    let path = paths.next()?;
    if paths.next().is_some() || !path.starts_with('/') || path.contains('\0') { return None; }
    Some(path)
}
pub fn cgroup_controllers() -> io::Result<String> {
    if !cfg!(target_os = "linux") {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Linux only"));
    }
    std::fs::read_to_string("/sys/fs/cgroup/cgroup.controllers")
}
pub fn self_cgroup() -> io::Result<String> {
    if !cfg!(target_os = "linux") {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Linux only"));
    }
    let raw = std::fs::read_to_string("/proc/self/cgroup")?;
    unified_cgroup(&raw).map(str::to_owned).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no unique unified cgroup entry"))
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeOutcome { Changed, Unavailable }
#[cfg(target_os = "linux")]
fn identities() -> io::Result<(std::path::PathBuf, std::path::PathBuf)> {
    Ok((std::fs::read_link("/proc/self/ns/user")?, std::fs::read_link("/proc/self/ns/uts")?))
}
/// Call ONLY in a disposable, single-threaded probe process. No workload,
/// mounts, hostname changes, UID mapping, privileges or host fallback.
#[cfg(target_os = "linux")]
pub fn disposable_namespace_probe() -> io::Result<ProbeOutcome> {
    use std::os::raw::c_int;
    const CLONE_NEWUSER: c_int = 0x10000000;
    const CLONE_NEWUTS: c_int = 0x04000000;
    unsafe extern "C" { fn unshare(flags: c_int) -> c_int; }
    let before = identities()?;
    // SAFETY: Linux C ABI, integer bitmask, no pointer arguments. Caller is
    // the dedicated single-threaded process; it exits after the diagnostic.
    if unsafe { unshare(CLONE_NEWUSER | CLONE_NEWUTS) } != 0 {
        let err = io::Error::last_os_error();
        if matches!(err.raw_os_error(), Some(1 | 13 | 22 | 28 | 38 | 87)) {
            eprintln!("namespace probe unavailable: {err}");
            return Ok(ProbeOutcome::Unavailable);
        }
        return Err(err);
    }
    let after = identities()?;
    if before.0 == after.0 || before.1 == after.1 {
        return Err(io::Error::other("namespace identity did not change"));
    }
    Ok(ProbeOutcome::Changed)
}
#[cfg(not(target_os = "linux"))]
pub fn disposable_namespace_probe() -> io::Result<ProbeOutcome> { Ok(ProbeOutcome::Unavailable) }
/// Run the fixed internal diagnostic only, never a caller-provided command.
pub fn namespace_probe_process() -> io::Result<ProbeOutcome> {
    #[cfg(target_os = "linux")]
    let before = identities()?;
    let status = std::process::Command::new(std::env::current_exe()?)
        .arg("--internal-namespace-probe").env_clear().status()?;
    #[cfg(target_os = "linux")]
    if before != identities()? {
        return Err(io::Error::other("parent namespace changed"));
    }
    match status.code() {
        Some(0) => Ok(ProbeOutcome::Changed),
        Some(77) => Ok(ProbeOutcome::Unavailable),
        _ => Err(io::Error::other("namespace child failed")),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn unified_entry() { assert_eq!(unified_cgroup("0::/user.slice/demo\n"), Some("/user.slice/demo")); }
    #[test] fn unified_hybrid() { assert_eq!(unified_cgroup("5:cpu:/old\n0::/\n"), Some("/")); }
    #[test] fn unified_absent() { assert_eq!(unified_cgroup("5:cpu:/old\n"), None); }
    #[test] fn unified_malformed() { assert_eq!(unified_cgroup("0::relative\n"), None); }
    #[test] fn unified_ambiguous() { assert_eq!(unified_cgroup("0::/a\n0::/b\n"), None); }
}
