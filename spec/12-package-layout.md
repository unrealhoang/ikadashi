# 12 · Package layout

## 12.1 What exists

The [workspace](../Cargo.toml) uses Rust 2024, a shared version, Rust 1.85 as the declared minimum and unpublished packages. The ranks below describe the intended direction of dependencies. Only the dependency check described below is currently automated.

| Location | Role | Current dependencies |
| --- | --- | --- |
| [ikadashi-machine](../crates/ikadashi-machine/src/lib.rs) · rank 0 | Deterministic coordination and fixture image | no_std with alloc, no Cargo dependencies |
| [ikadashi-runtime](../crates/ikadashi-runtime/src/lib.rs) · rank 1 | Experimental participant interfaces and host under [RFC 0001](../rfcs/0001-participant-boundary.md) | Machine and sans-io-time (default features disabled). Raft and slog for M1.5 tests only |
| [ikadashi-sim](../crates/ikadashi-sim/tests/p0.rs) · rank 1 | Synthetic histories and participant adapters | Machine, Raft and slog through dev-dependencies |
| [xtask](../xtask/src/main.rs) · tooling | Formatting, dependency check, tests and TLC | Standard library and external tools |
| [me1/](me1/) · specification | Executable finite models and controls | TLC, outside the Rust graph |

`cargo xtask layers` checks the machine's normal and build dependency tree across targets. It also rejects a simulator dependency in the runtime normal or build tree. It does not check a general rank graph or prove determinism. A test can exercise the machine without granting production code access to the test harness.

## 12.2 Proposed boundaries

Keep the live Raft adapter outside rank 0. Start with an integration-test adapter. If another host must share it, document why a package is needed. Keep third-party Raft types, networking and filesystem handles out of the decision layer.

| Need | Earliest gate | Proposed dependency rule |
| --- | --- | --- |
| Live consensus host | M1 | May depend on machine and raft-rs. No simulator dependency in normal builds. |
| Shared participant records | M2 | Introduce a small executor-free contract crate only if independent implementations need it. Keep the machine independent. |
| Storage implementation | M2 | Depend on agreed contracts. Never call host policy to decide which messages are safe. |
| Conformance driver | M2 | Drive participants through test dependencies. Keep production dependencies acyclic. |
| Reference application | M5 | Consume host semantics. Domain rules stay in the application. |

Before adding a package, show the second use or isolation requirement, contract ownership, allowed edges and an integration test. Extend the existing xtask check with a failing example for each new enforced edge. Avoid empty crates for future work.

## 12.3 Compatibility

Treat Rust API, journal format, snapshot format, command encoding and public event identity as separate compatibility decisions. A private crate can still write a persistent record that survives its build. Document readers, writers, migration and rejection of unsupported versions before the first durable format is relied on.
