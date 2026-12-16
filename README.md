# CONTAINER OMEGA ULTRA

<p align="center"><img src="docs/assets/omega.svg" alt="Container Omega Ultra" width="700"></p>

**Independent container engineering / Eigenständige Container-Engine**

[Architecture](docs/architecture.md) · [Roadmap](docs/roadmap.md) · [Evidence](docs/evidence.md)

> Wave 01 is an executable CLI and runtime-contract prototype, not an isolation runtime. Do not use it to run untrusted workloads.

## Quick start

Requires stable Rust (1.85+). No Docker, Podman, containerd, runc or external crates.

```sh
cargo test --locked
cargo run --locked -- probe
cargo run --locked -- plan demo /bin/echo hello
```

`probe` reports namespace-handle visibility, not isolation availability. `plan` validates an in-memory execution specification; `run` is deliberately refused until native isolation is proven.

## Target
Linux namespaces, cgroup v2, mount isolation, OCI interoperability, image/layer store, registry, build engine, networking, volumes, rootless security, daemon/API, CLI/SDK, multiplatform Studio. Windows/macOS target Linux containers through separately verified VM adapters.

## Status / Stand
Runtime contracts and a CLI are proposed. Native isolation, networking, image execution, VM integration and production security are **not implemented**. Keine Produktionsfreigabe. No automatic merge.
