# How we work

A test that names an interface commits us to that interface. Prefer an integration test that leaves several designs possible over a unit test that selects one by accident.

## 1. Decide what we can learn

State the problem and an observation that would distinguish a good solution from a bad one. Can we make that observation today without ruling out plausible designs?

- If yes, write the behavioral test first.
- If the question itself is unclear, run a small experiment. Record what it taught us about the shape of a solution and what would change our mind. Keep accidental details of the experiment out of the contract.

## 2. Build the test

Once the shape is clear, exercise the smallest observable boundary that captures the requirement. Prefer inputs and outcomes over internal steps, call counts or data structures. Isolate unavoidable interface choices in a test adapter. Check that the test catches a plausible failure before relying on it.

For example, after a write followed by an empty Ready, neither Ready can be acknowledged before durable confirmation. That observation leaves room for a queue, a compressed range or a different representation.

## 3. Implement the tested behavior

Make the test pass and keep existing checks green. As other problems occur to you, record each one with a concrete scenario, its consequence and any design decision it might affect. Leave those problems out of this implementation. A failure of the current contract belongs in the current test.

## 4. Review before widening scope

Present the result and open observations to the user. The user reviews, acknowledges and prioritizes the problems. For each selected problem, ask how it changes the shape of the solution and whether an earlier interface decision still holds. Begin the next cycle with a test or an experiment. Recording a concern does not assign it a priority.

Keep experiment evidence in [docs/reviews](docs/reviews). Add deferred decisions to the [single backlog](spec/13-backlog.md). Link each entry to its source review and link the review back to the decision ID. When an observation recurs, add its evidence to the existing entry. Preserve IDs and record the resolution when the user decides.

## Repository automation

Run `cargo xtask ci` before submitting a change. Add repository tasks to the dependency-free [xtask crate](xtask/src/main.rs) and keep CI on the same commands contributors run locally. See [the command list](README.md#run-the-checks) for focused checks.

## Planning and decisions

Use the [project plan](spec/00-README.md) to locate the relevant contract, [acceptance gate](spec/11-milestones.md) and [decision backlog](spec/13-backlog.md). Record evidence and bounds with any claim that a gate has passed. Use the [RFC template](rfcs/0000-template.md) for lasting changes described in [the decision process](rfcs/README.md).
