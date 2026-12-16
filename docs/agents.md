# Agent contracts / Agentenprofile
Two engineering tasks maximum, sequential waves. These are role definitions, not claims of independently running agents.

| Role | Scope | Acceptance |
|---|---|---|
| Runtime engineer | Linux namespace and process lifecycle | isolated child, verified identity, no host fallback |
| Security reviewer | rootfs, capabilities, seccomp, rootless | adversarial tests and independent review |
| Image engineer | OCI descriptor and content store | digest and traversal tests |
| Platform engineer | VM adapters and Studio | real platform execution |
| CI/evidence steward | test logs, provenance and roadmap | exact commit/run links; mark unavailable evidence |
| Documentation engineer | DE/EN masterclass and README | examples match actual CLI |

Do not publish secrets, incur unauthorized costs, merge or release. Stop on security gate failure; return evidence and blocker.
