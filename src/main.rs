use container_omega::{namespace_visibility, run, Spec};
use container_omega::host::{self, ProbeOutcome};
use container_omega::{native,hardening};
use container_omega::isolation::{IsolationPlan, Limits, Rootfs};

fn execute(args: Vec<String>) -> Result<(), &'static str> {
    match args.first().map(String::as_str) {
        Some("probe") if args.len() == 1 => {
            println!("platform: {}", std::env::consts::OS);
            for (name, visible) in namespace_visibility() { println!("{name}: handle visible={visible}"); }
            match host::self_cgroup() { Ok(p) => println!("unified cgroup: {p:?}"), Err(e) => println!("unified cgroup unavailable: {e}") }
            match host::cgroup_controllers() { Ok(c) => println!("cgroup controllers (visibility only): {:?}", c.trim()), Err(e) => println!("cgroup controllers unavailable: {e}") }
            println!("isolation execution: unsupported");
            Ok(())
        }
        Some("isolation-plan") if args.len() >= 6 => {
            let spec = Spec::new(&args[1], args[5..].to_vec())?;
            let rootfs = Rootfs::new(&args[2])?;
            let limits = Limits::new(args[3].parse().map_err(|_| "invalid memory bytes")?, args[4].parse().map_err(|_| "invalid PID limit")?)?;
            let p = IsolationPlan::new(spec, rootfs, limits)?;
            println!("Validated isolation plan: id={:?}, rootfs={:?}, memory={}, pids={}", p.id(), p.rootfs().as_str(), p.limits().memory_bytes(), p.limits().pids());
            println!("Lexical planning only; no mount or process started.");
            Ok(())
        }
        Some("plan" | "run") if args.len() >= 3 => {
            let spec = Spec::new(&args[1], args[2..].to_vec())?;
            if args[0] == "run" { return run(&spec); }
            println!("Validated plan: id={:?}, argv={:?}", spec.id, spec.argv);
            println!("No process started. Isolation not implemented.");
            Ok(())
        }
        _ => Err("usage: container-omega probe | namespace-check | mapped-check | policy-check | isolation-plan ID ROOTFS MEMORY_BYTES PIDS /PROGRAM [ARGS] | plan ID /PROGRAM [ARGS] | run ID /PROGRAM [ARGS]"),
    }
}
fn probe_exit(result: std::io::Result<ProbeOutcome>) -> std::process::ExitCode {
    match result {
        Ok(ProbeOutcome::Changed) => std::process::ExitCode::SUCCESS,
        Ok(ProbeOutcome::Unavailable) => std::process::ExitCode::from(77),
        Err(e) => { eprintln!("namespace diagnostic failed: {e}"); std::process::ExitCode::FAILURE }
    }
}
fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && args[0] == "--internal-policy-probe" {
        return probe_exit(hardening::fixed_policy_probe());
    }
    if args.len() == 1 && args[0] == "policy-check" {
        return probe_exit(hardening::policy_parent());
    }
    if args.len() == 1 && args[0] == "--internal-mapped-probe" {
        return probe_exit(native::mapped_probe_child());
    }
    if args.len() == 2 && args[0] == "--internal-pid-probe" {
        return probe_exit(native::pid_probe_child(&args[1]));
    }
    if args.len() == 1 && args[0] == "mapped-check" {
        let result = native::mapped_probe_process();
        match &result {
            Ok(ProbeOutcome::Changed) => println!("MAPPED_PROBE_CHANGED: outer parent unchanged"),
            Ok(ProbeOutcome::Unavailable) => println!("MAPPED_PROBE_UNAVAILABLE: no native acceptance"),
            Err(_) => {}
        }
        return probe_exit(result);
    }
    if args.len() == 1 && args[0] == "--internal-namespace-probe" {
        return probe_exit(host::disposable_namespace_probe());
    }
    if args.len() == 1 && args[0] == "namespace-check" {
        let result = host::namespace_probe_process();
        match &result {
            Ok(ProbeOutcome::Changed) => println!("NAMESPACE_CHANGED: user+uts, parent unchanged"),
            Ok(ProbeOutcome::Unavailable) => println!("NAMESPACE_UNAVAILABLE: no isolation claim"),
            Err(_) => {}
        }
        return probe_exit(result);
    }
    match execute(args) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); std::process::ExitCode::FAILURE }
    }
}
