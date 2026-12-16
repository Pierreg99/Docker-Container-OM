# Evidence / Nachweise

## Wave 01 (verified)
Commit [f91afc4f](https://github.com/Pierreg99/Docker-Container-OM/commit/f91afc4f49f78fc72d6e28c0b689ac412164100a).
- Push [49716805342](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49716805342), job 153150412594: success; 10 passed, 0 failed.
- PR [49716809242](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49716809242), job 153150426648: success; 10 passed, 0 failed.
- Both logs: Rust/Cargo 1.100.1, seven visible handles, validated CLI plan, execution refused. Same suite twice, not 20 distinct tests.
- Six foundation phases accepted at prototype scope. No isolation evidence.

## Wave 02 (verified)
22/22 tests passed in both runs. Push [49717466628](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49717466628), job 153152601605; PR [49717499535](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49717499535), job 153152715472. Both logs show actual NAMESPACE_CHANGED user+uts, parent unchanged (exit 0), cgroup-v2 diagnostics, isolation plan and exact refusal. No full workload containment. Phases 7–10 accepted only at diagnostic/contract scope. PR #2 observed already merged externally; main d620dc2e60d88c16a0ce6fa9c0a2b12cecd24d42.

## Wave 03 (pending)
34 unit tests defined on x86_64 Linux (22 retained, 12 new), including real openat2 directory and symlink rejection test. Fixed child mapping, mount/PID namespace handshake, PID 1 capability reduction and no_new_privs are implemented, native CI evidence pending. Exit 77 means unavailable, not accepted. No mount, pivot_root, actual cgroup write/delegation, seccomp, capability bounding-set/ambient policy or arbitrary execution. Local cargo unavailable; no local tests. No merge or release action.
