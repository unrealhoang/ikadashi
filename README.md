# Ikadashi · 筏師

Raft operator for [raft-rs](https://github.com/tikv/raft-rs). Ikadashi coordinates storage, transport, application and publication under a fixed set of timing contracts.

The first contract set, [ME-1](docs/ME-1-runtime-contracts.md), covers a replicated matching engine for one market. The [P0 review](docs/p0-review.md) maps coordination decisions to behavioral tests and bounded models. See [how we work](CONTRIBUTING.md) and the [first retrospective](docs/ready-prefix-review.md).

## Project plan

[Read the numbered specification](spec/00-README.md) for the design, the verification strategy and the proposed delivery gates. P0 is the merged synthetic baseline. The next proposed experiment drives a real Raft follower while its storage flush is delayed.

| Start here | Purpose |
| --- | --- |
| [Milestones](spec/11-milestones.md) | Scope, dependencies and pass/fail criteria from M0 to M5 |
| [Raft boundary](spec/03-raft-boundary.md) | First live integration experiment |
| [Testing](spec/08-testing.md) | Evidence and limits of each verification claim |
| [Package layout](spec/12-package-layout.md) | Current and proposed dependency rules |
| [Open questions](spec/13-open-questions.md) | Decisions due at each gate |
| [RFCs](rfcs/README.md) | Record changes to durable decisions |

## Run the checks

Run `cargo xtask ci` to reproduce CI locally. The [workspace task runner](xtask/src/main.rs) uses Rust 1.85 or later, rustfmt and Clippy. The TLC checks also use Java 21, curl and sha256sum.

| Command | Checks |
| --- | --- |
| `cargo xtask ci` | Rust checks followed by TLC |
| `cargo xtask rust` | Formatting, dependency boundary, Clippy and workspace tests |
| `cargo xtask layers` | Machine dependency boundary alone |
| `cargo xtask tlc` | All ME-1 models and their negative controls |

## Rust workspace

- [ikadashi-machine](crates/ikadashi-machine/src/coordination.rs) is a dependency-free, no_std decision layer using alloc. One coordinator represents one stream and incarnation.
- [ikadashi-sim](crates/ikadashi-sim/tests/p0.rs) drives synthetic storage, engine and downstream participants. The [Ready oracle](crates/ikadashi-sim/tests/ready_prefix.rs) also compares eligible prefixes to full histories.

The host owns actual raft-rs calls, message handoff, admission evidence, physical writer fencing and durable I/O.

## Model checks

The first run downloads the pinned TLA+ tools release into `.tools/`. The runner checks its SHA-256 digest and runs TLC in a temporary directory. Each model has a positive configuration and a deliberately broken one. The runner requires the specific expected invariant violation for each broken configuration.

| Model | What TLC checks | Negative control |
| --- | --- | --- |
| [ReadyPrefix](spec/me1/ReadyPrefix.tla) | Raft acknowledgements and deferred messages respect observed durability. Work eventually drains. | SkipEmpty acknowledges Ready 2 while Ready 1 is still unflushed. EarlyRelease advances before visibility. |
| [Publication](spec/me1/Publication.tla) | Event payloads remain recoverable until consumed. Each effect occurs once under fair delivery. | Unsafe compacts after snapshot capture while both trade payloads are still needed. RepeatEffect repeats an effect. |
| [Replacement](spec/me1/Replacement.tla) | A replaced request cannot receive the committed result. | ByIndex answers the displaced request. |
| [Composition](spec/me1/Composition.tla) | Durability, execution, output recovery and snapshot transitions compose across restart. | Volatile, Stale, Gap, BookOnly, Reset and Rollback weaken individual rules. |

See [bounds and controls](docs/p0-review.md) for the schedules, assumptions and limitations. These checks do not establish an unbounded proof.

## License

[MIT](LICENSE)
