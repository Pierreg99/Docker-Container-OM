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
