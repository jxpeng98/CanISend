---
name: design-principles
description: Resolve a CanISend product or architecture trade-off about data ownership, Pack boundaries, consent, offline behavior or delivery scope. Use when choosing what the project should permit or where a rule belongs.
---

# Decide what must stay true

Start with the user action at stake in [PRODUCT.md](../../../PRODUCT.md). Identify the
record or authority that could be lost. Consult the relevant accepted decision, including
later amendments. An old implementation or a successful test alone cannot authorize a new policy.

| Decision | Boundary to preserve | A useful counterexample |
| --- | --- | --- |
| [Kernel, Pack or adapter](../../../docs/architecture/rust-native/decisions/0018-adopt-a-generic-evidence-application-framework.md) | Put shared rules behind the application facade. A declarative Pack can name required materials and templates. | Would the rule force an academic CV into a generic grant? |
| [Application identity](../../../docs/architecture/rust-native/decisions/0020-adopt-a-neutral-multi-application-workspace-and-new-agent-surface.md) | Resolve the Application's exact Pack and revisions. Recover from canonical records and receipts. | Can a restored draft silently acquire the latest template or another Application's Evidence? |
| [Agent authority](../../../docs/architecture/rust-native/decisions/0023-prioritize-cli-first-local-agent-workflows.md) | Respect the user's selected scope, current Broker, exact preview and fresh export approval. | Would a reconnect, changed Source or denied form still permit a write? |
| [Managed rendering](../../../docs/architecture/rust-native/decisions/0006-embedded-resources-and-renderer.md) | Use verified embedded assets offline. [Standalone authoring](../../../docs/guides/typst-templates.md) has its own compiler and package path. | Can an offline installation render the same reviewed material without a system font or network fallback? |

Trace one affected call through the [owning layer](../../../.trellis/spec/backend/directory-structure.md).
Compare viable options against the same counterexample. State the decision, its cost and
what evidence would change it. Prefer the smallest reversible implementation within the
authorized scope. Surface an actual policy conflict to the owner before changing the boundary.
