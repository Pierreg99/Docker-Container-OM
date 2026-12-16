# Masterclass EN – Foundations
1. Build with `cargo build --locked`; test with `cargo test --locked`.
2. `cargo run --locked -- probe` reports visible namespace handles, cgroup path and controllers, not delegation.
3. `cargo run --locked -- namespace-check` launches only a fixed diagnostic process. Exit 0: user and UTS identities changed, parent unchanged; exit 77: unavailable/denied; exit 1: unexpected failure. No container execution.
4. `cargo run --locked -- isolation-plan demo /rootfs/demo 134217728 64 /bin/echo hello` validates a plan only; no filesystem access or mounts.
5. `cargo run --locked -- run demo /bin/echo hello` must fail. A lexical rootfs path is not secure path resolution. Upcoming lessons: UID/GID mappings, mount isolation, PID 1, cgroup delegation, privilege drop, OCI. Not implemented yet.
