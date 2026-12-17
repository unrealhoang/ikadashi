# Ikadashi · 筏師

Ikadashi is a [raft-rs](https://github.com/tikv/raft-rs) runtime project for **in-memory services that require a total order over their inputs**. Each replica applies the same committed sequence within a Raft group and can reconstruct its state from a snapshot and log.

A matching engine motivated the [ME-1 timing contracts](docs/ME-1-runtime-contracts.md). Any deterministic service meeting those contracts can use the same design. The [service histories](spec/09-service-histories.md) show how to test a service with only client replies and a Redis-like data structure server with an optional change feed.

The [P0 review](docs/reviews/p0-review.md) maps coordination decisions to behavioral tests and bounded models. See [how we work](CONTRIBUTING.md) and the [first retrospective](docs/reviews/ready-prefix-review.md).

## Try the SET/GET host

```sh
printf 'GET color\nSET color blue\nGET color\n' | cargo run --quiet -p ikadashi-runtime --example redis
```

Expected output is `(nil)`, `OK`, then `blue`. See the [application](crates/ikadashi-runtime/examples/redis/kv.rs), [host wiring](crates/ikadashi-runtime/examples/redis/main.rs) and [participant guarantees](docs/participants.md). This line-oriented example uses mock consensus, storage and transport. The [M1.5 integration test](docs/reviews/m15-review.md) runs the same KV application through three runtime instances with real raft-rs voters.

## Project plan

[Read the numbered specification](spec/00-README.md) for the design, the verification strategy and the proposed delivery gates. P0 is the merged synthetic baseline. The [M1 experiment](docs/reviews/m1-review.md) drives three real Raft voters with delayed storage and controlled transport.

| Start here | Purpose |
| --- | --- |
| [Milestones](spec/11-milestones.md) | Scope, dependencies and pass/fail criteria from M0 to M5 |
| [Raft boundary](spec/03-raft-boundary.md) | First live integration experiment |
| [Testing](spec/08-testing.md) | Evidence and limits of each verification claim |
| [Package layout](spec/12-package-layout.md) | Current and proposed dependency rules |
| [Decision backlog](spec/13-backlog.md) | Deferred decisions and their source reviews |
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
- [ikadashi-sim](crates/ikadashi-sim/tests/p0.rs) drives synthetic storage, application and downstream participants. The [Ready oracle](crates/ikadashi-sim/tests/ready_prefix.rs) also compares eligible prefixes to full histories.

The host owns actual raft-rs calls, message handoff, admission evidence, physical writer fencing and durable I/O.

## Model checks

The first run downloads the pinned TLA+ tools release into `.tools/`. The runner checks its SHA-256 digest and runs TLC in a temporary directory. Each model has a positive configuration and a deliberately broken one. The runner requires the specific expected invariant violation for each broken configuration.

| Model | What TLC checks | Negative control |
| --- | --- | --- |
| [ReadyPrefix](spec/me1/ReadyPrefix.tla) | Raft acknowledgements and deferred messages respect observed durability. Work eventually drains. | SkipEmpty acknowledges Ready 2 while Ready 1 is still unflushed. EarlyRelease advances before visibility. |
| [Publication](spec/me1/Publication.tla) | Event payloads remain recoverable until consumed. Each effect occurs once under fair delivery. | Unsafe compacts after snapshot capture while both event payloads are still needed. RepeatEffect repeats an effect. |
| [Replacement](spec/me1/Replacement.tla) | A replaced request cannot receive the committed result. | ByIndex answers the displaced request. |
| [Composition](spec/me1/Composition.tla) | Durability, execution, output recovery and snapshot transitions compose across restart. | Volatile, Stale, Gap, BookOnly, Reset and Rollback weaken individual rules. |

See [bounds and controls](docs/reviews/p0-review.md) for the schedules, assumptions and limitations. These checks do not establish an unbounded proof.

## License

[MIT](LICENSE)
