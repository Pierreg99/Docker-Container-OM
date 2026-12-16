# ADR-001: independent native container engine

Status: proposed, Wave 01. From scratch means independently authored engine code, not reimplementing kernels or avoiding open interoperability specifications.

| Criterion (weight) | Rust native core | Go core | Existing engine wrapper |
|---|---:|---:|---:|
| Independent runtime (35) | 5 | 5 | 1 |
| Memory safety (25) | 5 | 5 | 3 |
| Low-level control (25) | 5 | 4 | 2 |
| Delivery simplicity (15) | 3 | 4 | 5 |
| Weighted proposal score / 5 | 4.70 | 4.60 | 2.40 |

Scores are design judgments, not benchmarks. Choose Rust, with narrowly reviewed OS bindings when required. Never claim namespace visibility proves permission or containment.

## Threat model and acceptance
Untrusted images, archive paths, symlinks, mount propagation, registry payloads and workload syscalls are hostile. The native runtime must fail closed on missing isolation, cgroups, capabilities or policy. No privileged fallback. Explicit rootless design; no default host mounts; no plaintext secrets. Workload execution is disabled in Wave 01.

## Dependency graph
Contracts -> native namespace handshake -> root filesystem and mount isolation -> privilege drop and syscall policy -> isolated process tests -> image unpacking -> OCI integration -> network/storage -> daemon/API -> Studio and VM adapters.

## Benchmark proposal
Run identical workloads under matching kernel, filesystem, hardware, cgroup configuration and security policy. Measure cold/warm startup latency (p50/p95), memory and image extraction throughput over repeated runs, including failures. Compare to installed baseline only in an authorized test environment. No performance results exist.

## Rollback
All work is on a draft branch. Do not merge until required tests and independent review succeed.


## ADR-002: staged isolation (Wave 02)
Start with a fixed disposable process invoking Linux unshare for user+UTS only, comparing both identities and the parent identities. No arbitrary workload, UID map, mount or hostname mutation. Failure/denial is explicit, never a privileged fallback. cgroup visibility is not delegation. Rootfs strings are checked lexically only; a future mount backend must use kernel-resolved descriptor-relative paths, reject symlink/mount escape, isolate mount propagation, and verify privilege drop before permitting execution. The next acceptance gate is a real rootless UID/GID mapping handshake and mount/PID isolation in a dedicated permitted environment. Windows/macOS remain diagnostic/contracts only.


## ADR-003: fixed mapped diagnostic and descriptor-relative rootfs
A disposable non-root child maps exactly one real UID/GID after denying setgroups; it creates mount and PID namespaces and launches only the same binary as PID 1. Its no_new_privs flag and zero effective/permitted/inheritable capabilities are read back from procfs. No mount operation, UID range/subid policy, PID-1 supervisor, ambient/bounding-set policy, seccomp or arbitrary program. The mount namespace shares initial mount contents and does not prove containment. A separate x86_64 Linux openat2 backend resolves directories relative to a trusted directory descriptor with BENEATH, NO_SYMLINKS, NO_MAGICLINKS, NO_XDEV and no insecure fallback. It does not switch roots or authorize mount. Delegation preflight checks memory/pids subtree prerequisites only; cgroup ownership, write authorization and cleanup must be proven in a dedicated delegated subtree before enabling writes. Next gates: private mount propagation and root switch, independent adversarial tests, verified delegated cgroup limits and complete privilege/FD hygiene.

## ADR-004: independent hardening evidence
Stage-specific errno reporting identifies the blocked mapping step without changing runner security policy. Separate fixed x86_64 child closes FDs >=3 and verifies EBADF, applies no_new_privs and narrow seccomp controls, not a workload allowlist. Mapped diagnostic confirms private recursive mount propagation before any mount, drops bounding and ambient capabilities in PID 1 child, then after child exit runs an empty tmpfs pivot_root test in the mapped parent. Old root detached and root identity checked; no caller-provided mounts or workload. Mapping gate must succeed. Cgroup script is opt-in only, assumes trusted operator-provided delegated subtree, modifies only newly created empty child and verifies limit readback/removal. No task placement or enforcement benchmark. No sudo fallback, privileged runner or automatic cgroup writes. New native evidence pending.
