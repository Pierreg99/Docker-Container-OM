# Masterclass EN – Foundations
1. Build with `cargo build --locked`; test with `cargo test --locked`.
2. `cargo run --locked -- probe` reports visible namespace handles, cgroup path and controllers, not delegation.
3. `cargo run --locked -- namespace-check` launches only a fixed diagnostic process. Exit 0: user and UTS identities changed, parent unchanged; exit 77: unavailable/denied; exit 1: unexpected failure. No container execution.
4. `cargo run --locked -- isolation-plan demo /rootfs/demo 134217728 64 /bin/echo hello` validates a plan only; no filesystem access or mounts.
5. `cargo run --locked -- run demo /bin/echo hello` must fail. A lexical rootfs path is not secure path resolution. Upcoming lessons: UID/GID mappings, mount isolation, PID 1, cgroup delegation, privilege drop, OCI. Not implemented yet.

## Wave 03
`cargo run --locked -- mapped-check` checks only a fixed child process. Exit 0 verifies single-ID mapping, mount/PID namespace creation, PID 1 and reduced capability sets. Exit 77 is not acceptance. No mounts, root switch or cgroup writes. `cargo test --locked rootfs` tests real openat2 resolution on Linux x86_64. Mount containment and complete privilege policy remain open.
