//! cgroup v2 delegation preflight contract; never modifies a host cgroup.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Delegation { pub memory:bool,pub pids:bool,pub empty:bool }
impl Delegation {
    pub fn inspect(controllers:&str,subtree:&str,processes:&str)->Self {
        let has=|s:&str,name:&str| s.split_whitespace().any(|v|v==name);
        Self{memory:has(controllers,"memory")&&has(subtree,"memory"),pids:has(controllers,"pids")&&has(subtree,"pids"),empty:processes.trim().is_empty()}
    }
    /// This is a prerequisite only, never proof of write authority/delegation.
    pub fn prerequisites(self)->bool{self.memory&&self.pids&&self.empty}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn prerequisites_present(){assert!(Delegation::inspect("cpu memory pids","memory pids","").prerequisites());}
    #[test] fn missing_controller(){assert!(!Delegation::inspect("memory","memory pids","").prerequisites());}
    #[test] fn missing_subtree(){assert!(!Delegation::inspect("memory pids","memory","").prerequisites());}
    #[test] fn populated_parent(){assert!(!Delegation::inspect("memory pids","memory pids","123\n").prerequisites());}
}
