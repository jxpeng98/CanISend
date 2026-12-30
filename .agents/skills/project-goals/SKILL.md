---
name: project-goals
description: Define success measures, acceptance criteria or priorities for CanISend development. Connect an application journey to a subsystem test and identify what still requires real users or exact packages.
---

# Measure the outcome

A user should be able to turn their own records into reviewed, traceable local files,
revise them and recover the work. The user controls submission. Start with the affected
step in [the journey](../../../PRODUCT.md#primary-experience) and the
[current work order](../../../docs/superpowers/plans/2026-07-25-1.0-release-roadmap.md#33-approved-cli-first-delivery-sequence).

Pick the smallest observable result and one failure that would invalidate it. Run the
relevant check from the repository root when evaluating a change. Verify that the intended
test actually ran. A filtered run with zero matches supplies no evidence.

| User outcome | Measure and guardrail | Existing check |
| --- | --- | --- |
| Reuse confirmed facts with fewer interruptions | With explicit Auto opt-in, four groups on one Source require one form. Wrong quotations still fail and a different Source needs permission. | `cargo test --locked -p canisend --test mcp_protocol evidence_work_reuses` |
| Revise an existing application | Both Packs retain the corrected Source and bindings after restart. Track fresh review and export separately. | `cargo test --locked -p canisend --test mcp_protocol source_revision_survives` |
| Export complete, supported materials | Refuse an incomplete plan without mutation. Check all four academic PDFs for bilingual content and all five generic examples for local completion without submission. | `cargo test --locked -p canisend-app --test academic_package --test generic_examples` |
| Keep every reviewed item in the PDF | Extract all 20 markers in order across pages. Missing rendered glyphs must block export without leaking text. | `cargo test --locked -p canisend-io --test standalone_cv` or `cargo test --locked -p canisend-io --lib missing_glyphs_block` |
| Recover work without mixing applications | Compare Pack identities and canonical state after restore. Invalid recovery must fail closed. | `cargo test --locked -p canisend-store --test store_contract workspace_v4_recovery_preserves` |

Report the observed value, expected result, build, scope and remaining uncertainty.
For a rate, give numerator, eligible denominator and exclusions. Use the
[roadmap scorecard](../../../docs/superpowers/plans/2026-07-25-1.0-release-roadmap.md#18-product-and-validation-scorecard)
for release targets. Keep failed eligible attempts in the denominator. Mark absent
observations as unmeasured. Synthetic fixtures, maintainer checks and CI cannot count
toward the invited-user cohort. Use [Host acceptance](../../../docs/guides/agent-acceptance.md)
for human observations and the [release record](../../../RELEASE.md#current-state) for distribution claims.
