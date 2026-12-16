# 100-phase roadmap

Wave 01 phases 1–6 and Wave 02 phases 7–10 verified at prototype/diagnostic scope. Wave 03 phase 026 accepted for x86_64 descriptor-relative rootfs resolution, not root switch. Wave 04 extends partial phases 11–14, 17, 19, 22–25, 27–29; CI pending. No runtime containment acceptance. At most two parallel engineering tasks; no unauthorized spending or merges.

## Foundation
- [x] 001 Repository structure
- [x] 002 Runtime contract
- [x] 003 CLI probe
- [x] 004 Specification validation
- [x] 005 Lifecycle model
- [x] 006 Fail-closed run gate
- [x] 007 Kernel compatibility probe
- [x] 008 Native API boundary
- [x] 009 Error model
- [x] 010 Evidence protocol

## Linux runtime
- [ ] 011 User namespace mapping
- [ ] 012 PID namespace
- [ ] 013 Mount namespace
- [ ] 014 UTS namespace
- [ ] 015 IPC namespace
- [ ] 016 Network namespace
- [ ] 017 PID 1 reaping
- [ ] 018 Signal forwarding
- [ ] 019 Cgroup v2 delegation
- [ ] 020 Isolated execution integration

## Security
- [ ] 021 Threat model
- [ ] 022 Capabilities drop
- [ ] 023 No-new-privileges
- [ ] 024 Seccomp policy
- [ ] 025 Mount propagation
- [x] 026 Rootfs path resolution (Linux x86_64 directory descriptor scope)
- [ ] 027 Rootless configuration
- [ ] 028 Resource limits
- [ ] 029 Adversarial tests
- [ ] 030 Independent security review

## Images
- [ ] 031 OCI descriptor model
- [ ] 032 Digest validation
- [ ] 033 Manifest parser
- [ ] 034 Content store
- [ ] 035 Safe tar extraction
- [ ] 036 Layer whiteouts
- [ ] 037 Overlay snapshots
- [ ] 038 Registry authentication
- [ ] 039 Registry pull
- [ ] 040 Registry push

## Networking
- [ ] 041 Network model
- [ ] 042 Bridge backend
- [ ] 043 Virtual ethernet
- [ ] 044 IPAM
- [ ] 045 DNS service
- [ ] 046 Port forwarding
- [ ] 047 Firewall policy
- [ ] 048 Network isolation
- [ ] 049 IPv6
- [ ] 050 Network integration tests

## Storage
- [ ] 051 Volume metadata
- [ ] 052 Bind mount policy
- [ ] 053 Named volumes
- [ ] 054 Snapshot catalog
- [ ] 055 Quota handling
- [ ] 056 Garbage collection
- [ ] 057 Export
- [ ] 058 Import
- [ ] 059 Backup restore
- [ ] 060 Storage integration tests

## Build
- [ ] 061 Build recipe parser
- [ ] 062 Build context
- [ ] 063 Context exclusions
- [ ] 064 Build graph
- [ ] 065 Isolated steps
- [ ] 066 Cache keys
- [ ] 067 Multi-stage builds
- [ ] 068 Image export
- [ ] 069 Build provenance
- [ ] 070 Build integration tests

## Services
- [ ] 071 Versioned daemon protocol
- [ ] 072 Local socket permissions
- [ ] 073 Lifecycle persistence
- [ ] 074 Event stream
- [ ] 075 Log retrieval
- [ ] 076 Health checks
- [ ] 077 Compose-like specification
- [ ] 078 Scheduling
- [ ] 079 CLI completion
- [ ] 080 Typed SDK

## Platforms
- [ ] 081 Linux packages
- [ ] 082 Windows VM adapter
- [ ] 083 macOS VM adapter
- [ ] 084 VM networking
- [ ] 085 VM storage
- [ ] 086 Desktop Studio
- [ ] 087 Image browser
- [ ] 088 Container dashboard
- [ ] 089 Accessibility
- [ ] 090 Platform integration tests

## Release
- [ ] 091 Fuzzing
- [ ] 092 Differential compatibility tests
- [ ] 093 Benchmarks
- [ ] 094 SBOM
- [ ] 095 Dependency review
- [ ] 096 Reproducible builds
- [ ] 097 Signed provenance
- [ ] 098 DE/EN masterclass
- [ ] 099 Release review
- [ ] 100 Release candidate

