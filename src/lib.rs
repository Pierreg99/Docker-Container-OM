//! Independent runtime contracts; arbitrary workload execution remains disabled.
pub mod isolation;
pub mod host;
pub mod native;
pub mod hardening;
pub mod rootfs;
pub mod cgroup;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub id: String,
    pub argv: Vec<String>,
}
impl Spec {
    pub fn new(id: &str, argv: Vec<String>) -> Result<Self, &'static str> {
        if id.is_empty() || id.len() > 64 || !id.as_bytes()[0].is_ascii_alphanumeric()
            || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
            return Err("invalid container id");
        }
        let program = argv.first().ok_or("missing executable")?;
        if !program.starts_with('/') || program == "/" || argv.iter().any(|a| a.contains('\0')) {
            return Err("expected absolute executable and NUL-free arguments");
        }
        if program.split('/').any(|p| p == "." || p == "..") {
            return Err("executable must not contain traversal components");
        }
        Ok(Self { id: id.into(), argv })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Created, Running, Stopped, Deleted }
impl State {
    /// Model only: transitions are not observations of kernel processes.
    pub fn transition(self, next: Self) -> Result<Self, &'static str> {
        match (self, next) {
            (Self::Created, Self::Running | Self::Deleted)
            | (Self::Running, Self::Stopped)
            | (Self::Stopped, Self::Running | Self::Deleted) => Ok(next),
            _ => Err("invalid lifecycle transition"),
        }
    }
}
pub fn namespace_visibility() -> Vec<(&'static str, bool)> {
    ["user", "pid", "mnt", "net", "uts", "ipc", "cgroup"]
        .into_iter().map(|name| {
            let path = Path::new("/proc/self/ns").join(name);
            (name, cfg!(target_os = "linux") && std::fs::read_link(path).is_ok())
        }).collect()
}
/// Until isolation is established, refuse workload execution on all platforms.
pub fn run(_spec: &Spec) -> Result<(), &'static str> {
    Err("native isolation not implemented; workload execution refused")
}
#[cfg(test)]
mod tests {
    use super::*;
    fn args(s: &str) -> Vec<String> { vec![s.into()] }
    #[test] fn valid_spec() { assert!(Spec::new("demo-1", args("/bin/echo")).is_ok()); }
    #[test] fn invalid_ids() {
        for id in ["", "../bad", "-bad", "a/b", "a b", "ä"] {
            assert!(Spec::new(id, args("/bin/echo")).is_err());
        }
    }
    #[test] fn excessive_id() { assert!(Spec::new(&"a".repeat(65), args("/bin/echo")).is_err()); }
    #[test] fn invalid_programs() {
        for p in ["", "/", "echo", "/a/../b", "/a/./b", "/a\0b"] {
            assert!(Spec::new("ok", args(p)).is_err());
        }
    }
    #[test] fn missing_argv() { assert!(Spec::new("ok", vec![]).is_err()); }
    #[test] fn nul_argument() {
        assert!(Spec::new("ok", vec!["/bin/echo".into(), "x\0y".into()]).is_err());
    }
    #[test] fn lifecycle() {
        let s = State::Created.transition(State::Running).unwrap();
        let s = s.transition(State::Stopped).unwrap();
        assert_eq!(s.transition(State::Deleted), Ok(State::Deleted));
    }
    #[test] fn illegal_lifecycle() {
        assert!(State::Deleted.transition(State::Running).is_err());
        assert!(State::Running.transition(State::Deleted).is_err());
        assert!(State::Created.transition(State::Stopped).is_err());
    }
    #[test] fn refuses_execution() {
        assert!(run(&Spec::new("ok", args("/bin/echo")).unwrap()).is_err());
    }
    #[test] fn probe_has_expected_names() { assert_eq!(namespace_visibility().len(), 7); }
}
