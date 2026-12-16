use container_omega::{namespace_visibility, run, Spec};
fn execute(args: Vec<String>) -> Result<(), &'static str> {
    match args.first().map(String::as_str) {
        Some("probe") if args.len() == 1 => {
            println!("platform: {}", std::env::consts::OS);
            for (name, visible) in namespace_visibility() {
                println!("{name}: handle visible={visible}");
            }
            println!("isolation execution: unsupported");
            Ok(())
        }
        Some("plan" | "run") if args.len() >= 3 => {
            let spec = Spec::new(&args[1], args[2..].to_vec())?;
            if args[0] == "run" { return run(&spec); }
            println!("Validated plan: id={:?}, argv={:?}", spec.id, spec.argv);
            println!("No process started. Isolation not implemented.");
            Ok(())
        }
        _ => Err("usage: container-omega probe | plan ID /absolute/program [ARGS] | run ID /absolute/program [ARGS]"),
    }
}
fn main() -> std::process::ExitCode {
    match execute(std::env::args().skip(1).collect()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); std::process::ExitCode::FAILURE }
    }
}
