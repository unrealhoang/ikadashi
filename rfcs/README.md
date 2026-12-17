# Design decisions

The [project plan](../spec/00-README.md) describes the current baseline and proposals. The [ME-1 contract](../docs/ME-1-runtime-contracts.md) defines the required behavior. This directory records why a lasting choice changed. The original contract and P0 review retain their existing provenance.

Use a short RFC when a decision changes an externally relied-on guarantee, an on-disk or wire representation, a package boundary, or a milestone's acceptance criteria. A focused bug fix or experiment can follow [the normal development cycle](../CONTRIBUTING.md) directly.

1. Copy [the template](0000-template.md) to the next four-digit number and a descriptive name. Reference the relevant D entry and history.
2. Compare alternatives using the same observable test. State which result would change the recommendation. Leave room for the user to prioritize unrelated discoveries.
3. On acceptance, update the affected chapters and the decision register together. Preserve the accepted rationale. Supersede it with a linked decision if later evidence changes the conclusion.

## Index

[0001 · Experimental participant boundary](0001-participant-boundary.md) — Proposed.
