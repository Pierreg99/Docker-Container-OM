# Evidence / Nachweise

## Wave 01 (verified)
Commit [f91afc4f](https://github.com/Pierreg99/Docker-Container-OM/commit/f91afc4f49f78fc72d6e28c0b689ac412164100a).
- Push [49716805342](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49716805342), job 153150412594: success; 10 passed, 0 failed.
- PR [49716809242](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49716809242), job 153150426648: success; 10 passed, 0 failed.
- Both logs: Rust/Cargo 1.100.1, seven visible handles, validated CLI plan, execution refused. Same suite twice, not 20 distinct tests.
- Six foundation phases accepted at prototype scope. No isolation evidence.

## Wave 02 (verified)
22/22 tests passed in both runs. Push [49717466628](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49717466628), job 153152601605; PR [49717499535](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49717499535), job 153152715472. Both logs show actual NAMESPACE_CHANGED user+uts, parent unchanged (exit 0), cgroup-v2 diagnostics, isolation plan and exact refusal. No full workload containment. Phases 7–10 accepted only at diagnostic/contract scope. PR #2 observed already merged externally; main d620dc2e60d88c16a0ce6fa9c0a2b12cecd24d42.

## Wave 03 (verified tests; partial native evidence)
34/34 passed in both runs at 4f2e2cd8: [push 49718428560](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49718428560), job 153155803492; [PR 49718441661](https://github.com/Pierreg99/Docker-Container-OM/actions/runs/49718441661), job 153155848893. Native openat2 directory/symlink tests passed; actual user+UTS namespace creation confirmed. Mapped probe exit 77, Permission denied (errno 13), exact stage not logged; UID/GID mapping, PID/mount namespace and privilege drop NOT_VERIFIED. Workload refusal confirmed. Phase 026 accepted only as descriptor-relative rootfs directory resolution on Linux x86_64; root switch separate.

## Wave 04 (pending)
42 tests defined on x86_64 Linux (34 retained, 8 new). Independent seccomp/FD diagnostic, stage-specific mapping diagnostics, private propagation, capability bounding/ambient drop and fixed empty tmpfs pivot_root probe implemented, native CI evidence pending. Seccomp test denies getppid, allows getpid; NOT workload sandbox policy. Operator-only cgroup script requires preauthorized empty delegated cgroup and explicit opt-in; actual delegation NOT_RUN. Local build/test NOT_RUN. No workload execution enabled. No merge or release action.
