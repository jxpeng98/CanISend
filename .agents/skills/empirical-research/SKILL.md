---
name: empirical-research
description: Evaluate a proposed CanISend improvement, external idea or suspected regression with a reproducible comparison. Use when a decision depends on evidence about behavior, effort, performance or safety.
---

# Test a proposal against the current behavior

1. State the proposed change and the observation that would make you reject it.
   If the boundary or success measure is unclear, consult the relevant
   [decision](../design-principles/SKILL.md) or [measure](../project-goals/SKILL.md).
   Treat an external recommendation as a hypothesis. Check its original context.
2. Establish the baseline from the affected path. Record the revision, relevant local
   changes and fixture. Use the [smallest owning check](../../../CONTRIBUTING.md#minimum-sufficient-checks).
   Compare the alternative under the same conditions. Include a case that should succeed
   and one that must still be refused. A counterexample can settle a correctness question
   before any benchmark. For timing claims, compare repeated runs on equivalent builds
   and state the sample count, variation and cache conditions.
3. Use isolated synthetic inputs. Keep real Workspaces, approval forms and historical
   release evidence untouched. Retain only [safe observations](../../../.trellis/spec/backend/logging-guidelines.md).
   A missing tool, skipped test or unavailable Host is a limitation.
4. Act on the evidence within scope. Adopt a measured improvement, narrow it if a
   guardrail fails, or retain the baseline and explain why. Record the result once in
   the existing plan or review. Separate measured results from predictions.

## Example — reject a shortcut before timing it

Could scanning Typst source for unsupported characters replace checking shaped glyphs?
Run `cargo test --locked -p canisend-io --lib missing_glyphs_block_pdf_export_without_echoing_private_text`
and inspect the two [fixture inputs](../../../crates/canisend-io/src/render.rs).
Both contain U+10348. Only the nested text on page two is rendered. A rule that rejects
every occurrence also blocks the unused binding. That false rejection disqualifies the
replacement. The test says nothing about its speed.
