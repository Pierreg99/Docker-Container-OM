# CONTAINER OMEGA ULTRA

<p align="center"><img src="docs/assets/omega.svg" alt="Container Omega Ultra" width="700"></p>

**Independent container engineering / Eigenständige Container-Engine**

[Explore architecture](docs/architecture.md) · [100-phase roadmap](docs/roadmap.md) · [Verified evidence](docs/evidence.md) · [Masterclass DE](docs/masterclass-de.md) · [Masterclass EN](docs/masterclass-en.md) · [Agent profiles](docs/agents.md)

<p align="center"><img src="docs/assets/runtime.svg" alt="Runtime contracts, native diagnostic, and disabled workload execution" width="700"></p>

> Wave 03 adds fixed mapped namespace and privilege diagnostics, descriptor-relative rootfs resolution and cgroup prerequisites. Not a usable isolation runtime. Do not execute untrusted workloads.

## Quick start
Requires Rust 1.85+. No Docker, Podman, containerd, runc or external Rust crates.

```sh
cargo test --locked
cargo run --locked -- probe
cargo run --locked -- namespace-check
cargo run --locked -- mapped-check
cargo run --locked -- isolation-plan demo /rootfs/demo 134217728 64 /bin/echo hello
```

Namespace-check: exit 0 = user and UTS identities changed in fixed child, parent unchanged; exit 77 = unavailable; exit 1 = failure. Cgroup visibility does not prove delegation. Rootfs planning is lexical only. `run` deliberately refuses all workloads.

## Target
Linux namespaces, cgroup v2, mount isolation, OCI interoperability, image/layer store, registry, build engine, networking, volumes, rootless security, daemon/API, CLI/SDK, multiplatform Studio. Windows/macOS target Linux containers through separately verified VM adapters.

## Status / Stand
Wave 01: 10 verified; Wave 02: 22 verified and actual user+UTS namespace creation confirmed. Wave 03: 34 tests defined on Linux x86_64, new evidence pending. Mapped-check is fixed diagnostics only; exit 77 means unavailable. Native workload isolation, networking, image execution, VM integration and production security **not implemented**. Keine Produktionsfreigabe. No automatic merge.
