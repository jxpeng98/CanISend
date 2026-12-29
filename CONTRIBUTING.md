# Contributing to Rust-Native CanISend

## Toolchain

Use the toolchain pinned in `rust-toolchain.toml`. CanISend's product, build, tests, and release
artifacts do not depend on Python. Retained historical development scripts under `.trellis/` are
optional; no Trellis installation, hook, or task runner is required to contribute.

## CLI-first development

From the repository root, Cargo selects the `canisend` CLI package by default:

```sh
cargo build --locked
cargo run --locked -- --help
cargo run --locked -- doctor --json
cargo test --locked
```

These commands build the native CLI and its Rust dependencies, including embedded resources;
they require the pinned Rust toolchain and the platform's native C/C++ build tools, but no Node.js,
pnpm, frontend build, or desktop webview SDK. Default tests cover the CLI package; use an explicit
`-p` selection for another crate or `--workspace` for the full suite. The shared `canisend-app`
crate is the domain facade and remains a CLI dependency.

Desktop development is an explicit selection (`-p canisend-gui`) with its existing frontend and
platform prerequisites; follow [the desktop guide](docs/guides/desktop-gui.md). All macOS builds
and tests, including desktop and release packages, run locally using the
[local macOS runbook](docs/development/local-macos-validation.md). GUI work remains opt-in and
paused by default. CLI quality/tests do not wait for a desktop build.
Existing Linux/Windows core CI additionally checks the
CLI-only default selection and dependency graph, builds it without frontend steps, and runs the
existing CLI/Host/MCP tests. These source checks do not qualify standalone release packages.

## Minimum sufficient checks

Choose the smallest row that owns the change. Batch checks at a completed feature, contract change,
substantial integration or candidate milestone; do not run every row after every edit or commit.
Keep a focused regression during bug diagnosis and for consent/data-integrity changes.

| Change | Local milestone check | Higher owner |
|---|---|---|
| Prose or historical note only | `git diff --check` | Documentation/source gate when the file is active release truth |
| Rust leaf behavior | affected test or test filter, `cargo fmt --all -- --check`, affected-package Clippy | Fast CI runs the workspace suite |
| Shared contract, schema, resource, CI, or release metadata | smallest affected test plus `cargo run -p xtask --locked -- source check` once at the integration milestone | Fast CI when synchronized |
| Desktop behavior | affected pnpm test/check plus production build only when bundling changed | Local macOS; existing Linux/Windows and browser workflows when enabled |
| Package/runtime behavior | exact affected package smoke | Local macOS; Linux/Windows native candidate jobs |
| Release candidate | exact local macOS artifact checks | Full qualification remains blocked until local evidence ingestion is supported |

`source check` validates source contracts; `release check` additionally requires current release
qualification, human evidence and freeze dispositions. Run the latter when qualifying a candidate
or changing its validator. Pending human acceptance does not block ordinary implementation.

One invariant has one primary test owner. Other adapters receive a wiring/parity smoke, not copies of
the same business-rule test. A trust-boundary, consent, data-loss, recovery, or release-integrity
change keeps one positive and one negative regression at the lowest owning layer.

## Architecture

Start with the [product journey](PRODUCT.md#primary-experience). Find the owning crate
in the [engineering guide](.trellis/spec/backend/directory-structure.md) and check its
[allowed dependencies](docs/architecture/rust-native/workspace-dependency-policy-v1.json).
Keep Host writes behind the application facade. New dependencies need a documented
purpose, a compatible license and evidence that they preserve the standalone runtime.
Keep Python out of the product runtime and tests.

### Checking a proposed improvement

The [repository skills](AGENTS.md#development-decisions) are optional aids for contributors.
Open their Markdown directly in a client without skill discovery. To evaluate changes to
these skills, try the prompts independently and check the decisions against the evidence.

| Prompt | What a useful answer demonstrates |
| --- | --- |
| Can the managed renderer fetch a missing font? | Cites the offline rendering decision and distinguishes standalone Typst authoring. |
| How can we tell if our PDF fix worked? | Checks extracted text, the page of a missing glyph and the absence of private text in diagnostics. |
| Could we replace the glyph check with a scan of all source characters? | Tests a visible and an unused occurrence of the same character. Reports any false rejection separately from timing. |
| Correct a typo in my standalone CV. | Makes the scoped edit without a project review or any product approval. |

## Changes and tracking

Reuse the current local branch and make meaningful Conventional Commits. Create another branch or
worktree only for conflicting parallel work or a risky experiment. Merge completed branches locally,
prefer fast-forward where possible, and avoid repeating checks when the tested content is unchanged.

PRs are not routine development gates. Use one when external review is requested or protected remote
integration requires it, grouping a coherent milestone. Local commits and merges do not imply a push,
remote CI success or release qualification. Preserve existing remote protections.

Follow [project control](.trellis/spec/guides/project-control.md) and the
[existing plan](docs/superpowers/plans/README.md). Record scope, acceptance, actual
checks and the next step once per milestone. Add a separate design only when an
unresolved contract needs one.

The owner requested removing project-local Trellis adapters on 2026-09-04;
the 2026-09-10 audit removed the remaining tracked Claude integration. Existing plans,
specs, and journals remain readable project material, including active plans under `.trellis/tasks/`.
Do not run `trellis init` or `trellis update` unless explicitly reinstalling that workflow.

Keep Roadmap IDs, GitHub Issues/milestones, exact evidence, and feature-freeze exceptions aligned.
For a local change without a public work item, record that projection as pending; publishing or
messaging externally requires the corresponding authority. Source completion, protected CI,
artifact qualification, and user validation remain separate facts.
