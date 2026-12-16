# Ikadashi · 筏師

Raft operator for [raft-rs](https://github.com/tikv/raft-rs). Ikadashi coordinates storage, transport, application and publication under a fixed set of timing contracts.

The first contract set, [ME-1](docs/ME-1-runtime-contracts.md), covers a replicated matching engine for one market. The first Rust decision follows the ReadyPrefix model. See [how we work](CONTRIBUTING.md) and the [first retrospective](docs/ready-prefix-review.md).

## Run the checks

Run `cargo xtask ci` to reproduce CI locally. The [workspace task runner](xtask/src/main.rs) uses Rust 1.85 or later, rustfmt and Clippy. The TLC checks also use Java 21, curl and sha256sum.

| Command | Checks |
| --- | --- |
| `cargo xtask ci` | Rust checks followed by TLC |
| `cargo xtask rust` | Formatting, dependency boundary, Clippy and workspace tests |
| `cargo xtask layers` | Machine dependency boundary alone |
| `cargo xtask tlc` | Both ME-1 models and their negative controls |

## Rust workspace

- [ikadashi-machine](crates/ikadashi-machine/src/lib.rs) is a dependency-free, no_std crate. Given released Ready batches and observed storage receipts, it identifies the highest Ready safe for acknowledgement and deferred sends.
- [ikadashi-sim](crates/ikadashi-sim/tests/ready_prefix.rs) drives the machine from a separate test crate. It compares observable eligibility against a full-history oracle. The machine never depends on the simulator.

This boundary is internal. A future caller owns actual raft-rs calls, message handoff and incarnation fencing.

## Model checks

The first run downloads the pinned TLA+ tools release into `.tools/`. The runner checks its SHA-256 digest and runs TLC in a temporary directory. Each model has a positive configuration and a deliberately broken one. The runner requires the specific expected invariant violation for each broken configuration.

| Model | What TLC checks | Negative control |
| --- | --- | --- |
| [ReadyPrefix](spec/me1/ReadyPrefix.tla) | Raft acknowledgements and deferred messages respect observed durability. Work eventually drains. | SkipEmpty acknowledges Ready 2 while Ready 1 is still unflushed. |
| [Publication](spec/me1/Publication.tla) | Event payloads remain recoverable until consumed. Each effect occurs once under fair delivery. | Unsafe compacts after snapshot capture while both trade payloads are still needed. |

## Model boundaries

**ReadyPrefix** abstracts one RawNode lifetime with three Ready batches. Their write counts are 1, 0 and 1. Submission, visibility and release form one transition. Flushing and learning about a flush are independent. Each batch has one deferred message. The model permits cumulative notifications and assumes weak fairness of all five actions for progress.

**Publication** starts with two committed commands. They emit two events and zero events respectively. IDs stand for immutable payloads. One consumer atomically deduplicates and applies each effect. The publisher can resend before confirmation, and events can arrive out of order. One optional failover drops volatile messages and reconstructs pending outputs from retained history. This instance uses consumer confirmation as the retention boundary. Snapshot capture represents a complete durable order-book snapshot without event payloads. Liveness assumes weak fairness for application, sending and consumption.

Both models permit terminal stuttering. The configurations disable deadlock reports and use explicit temporal properties for progress. These are bounded checks of separate models. Composition, real storage recovery, membership, snapshot installation and refinement against raft-rs remain open.

## License

[MIT](LICENSE)
