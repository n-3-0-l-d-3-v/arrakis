# Arrakis 0.1.1 candidate

Branch `codex/arrakis-0.1.1` builds on d4fbe46 and the existing 6160bd1
Serde refresh. faeca83 bounds CLI reads and guest memory. 95ce599 fixes
replay path quoting and JSON behavior. First-run work remains separate.

Windows x64, Rust 1.98.1. Root fmt, Clippy with warnings denied and 30
locked release tests passed. All 805 subsystem tests passed. Nine mirror
trees matched their upstream HEADs. Cargo audit found no warnings or
vulnerabilities in the root lockfile. Logs live in the external
`D:/Neil-GitHub-Projects/arrakis-target` directory.

Use `verified-011/<short-commit>/dist` there for the Windows ZIP and SHA-256.
Check native Release workflow results for all four targets before tagging.
CI runs on main and PRs. Git Credential Manager has the owner account,
but the active GitHub API identity had read access only. Docker was offline.
Repeat packaging after integrating first-run work. Obtain approval before
publishing. The VM is in-process and instruction traces consume host memory.
