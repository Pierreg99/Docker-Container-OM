//! Validated planning contracts, not kernel isolation.
use crate::Spec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rootfs(String);
impl Rootfs {
    /// Lexical policy only; never authorizes a mount or filesystem access.
    pub fn new(path: &str) -> Result<Self, &'static str> {
        if path.len() > 4096 || !path.starts_with('/') || path == "/" || path.contains('\0') ||
           path[1..].split('/').any(|p| p.is_empty() || p == "." || p == "..") {
            return Err("rootfs must be a non-root canonical lexical absolute path");
        }
        Ok(Self(path.into()))
    }
    pub fn as_str(&self) -> &str { &self.0 }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits { memory_bytes: u64, pids: u32 }
impl Limits {
    pub fn new(memory_bytes: u64, pids: u32) -> Result<Self, &'static str> {
        if memory_bytes < 4096 || pids == 0 { return Err("invalid resource limits"); }
        Ok(Self { memory_bytes, pids })
    }
    pub fn memory_bytes(self) -> u64 { self.memory_bytes }
    pub fn pids(self) -> u32 { self.pids }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsolationPlan {
    spec: Spec, rootfs: Rootfs, limits: Limits,
}
impl IsolationPlan {
    pub fn new(spec: Spec, rootfs: Rootfs, limits: Limits) -> Result<Self, &'static str> {
        // Revalidate the public Wave 01 Spec fields at this boundary.
        let spec = Spec::new(&spec.id, spec.argv)?;
        Ok(Self { spec, rootfs, limits })
    }
    pub fn id(&self) -> &str { &self.spec.id }
    pub fn rootfs(&self) -> &Rootfs { &self.rootfs }
    pub fn limits(&self) -> Limits { self.limits }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rootfs_valid() { assert_eq!(Rootfs::new("/var/lib/omega/root").unwrap().as_str(), "/var/lib/omega/root"); }
    #[test] fn rootfs_rejects_bad_paths() {
        for p in ["", "/", "relative", "/a/..", "/a/./b", "//a", "/a/", "/a\0b"] { assert!(Rootfs::new(p).is_err(), "{p:?}"); }
    }
    #[test] fn rootfs_length_bound() { assert!(Rootfs::new(&format!("/{}", "a".repeat(4096))).is_err()); }
    #[test] fn limits_valid() { let l = Limits::new(134217728, 64).unwrap(); assert_eq!((l.memory_bytes(), l.pids()), (134217728, 64)); }
    #[test] fn limits_invalid() { assert!(Limits::new(0, 64).is_err()); assert!(Limits::new(4096, 0).is_err()); }
    #[test] fn plan_valid() {
        let p = IsolationPlan::new(Spec::new("demo", vec!["/bin/echo".into()]).unwrap(), Rootfs::new("/rootfs/demo").unwrap(), Limits::new(4096, 1).unwrap()).unwrap();
        assert_eq!(p.id(), "demo"); assert_eq!(p.rootfs().as_str(), "/rootfs/demo");
    }
    #[test] fn plan_rechecks_mutated_spec() {
        let mut s = Spec::new("demo", vec!["/bin/echo".into()]).unwrap(); s.id = "../bad".into();
        assert!(IsolationPlan::new(s, Rootfs::new("/rootfs/demo").unwrap(), Limits::new(4096, 1).unwrap()).is_err());
    }
}
