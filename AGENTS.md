# CanISend

Local-first Rust framework for evidence-bound applications. The kernel owns evidence,
consent, review, export, recovery and audit; declarative workflow Packs supply domain
vocabulary and templates. Academic jobs are one reference Pack. CLI delivery is current;
GUI work and full native release qualification remain paused.

## Development decisions

Use the relevant repository skill when a choice is open. Routine edits can go straight
to the owning code or document. These skills are independent of the Agent Skills
installed in an applicant's Workspace.

| Question | Repository skill |
| --- | --- |
| Which rule or layer owns this decision? | [$design-principles](.agents/skills/design-principles/SKILL.md) |
| What outcome would count as success? | [$project-goals](.agents/skills/project-goals/SKILL.md) |
| Does a proposed change improve that outcome? | [$empirical-research](.agents/skills/empirical-research/SKILL.md) |

## Working here

- Follow the user's authorized outcome. Reuse the current branch and existing plan;
  record scope, actual checks and remaining work once. Create a PR when remote rules
  require it; preserve user changes and use Conventional Commits.
- Accepted ADRs own decisions, the [roadmap](docs/superpowers/plans/2026-07-25-1.0-release-roadmap.md)
  owns ordering, and machine records/exact artifacts own release facts. See
  [project control](.trellis/spec/guides/project-control.md) for integration and release details.
- Read the relevant [engineering guide](.trellis/spec/backend/index.md) for the layer
  being changed. Existing `.trellis/` plans and specs are reference documents, not
  execution gates. Do not regenerate Trellis hooks or adapters without an explicit request.
- Keep domain rules in the shared application/kernel layer. Adapters use the application
  facade; they must not write SQLite, Blobs or managed projections directly.
- Preserve evidence, consent, path integrity and recovery controls. Synthetic user
  responses belong only in isolated tests; never answer a real user's consent form.

For repository-owned parser/dependency assurance, see the
[scope and test guide](docs/development/defensive-assurance-routing.md).

## Verification

Use the smallest owning regression. Rust changes also need formatting and relevant
Clippy. Documentation-only changes need relevant link/config checks, not Rust tests.
At a resource, public-contract, CI or integration milestone, run
`cargo run -p xtask --locked -- source check`; Fast CI owns the complete remote suite.
Packaging changes also need exact-package installation and lifecycle checks.
Report source checks, remote CI, artifact qualification and real-user acceptance separately.

<!-- canisend:typst-preview:start -->
## Typst templates

For standalone files, run `typst --version` first. Both packages require Typst 0.15.0 or later.
Import `@preview/modernpro-cv:2.2.0` for CVs and `@preview/modernpro-coverletter:1.1.0` for
letters and statements. Use the [template guide](docs/guides/typst-templates.md) for long
lists and upgrades. If a package is unavailable, verify the same-named `@local` package and
version against the guide's SHA-256 before using it in a temporary copy.
Keep these pins aligned with `release/modernpro-sources.json` and the embedded template contract.
`scripts/sync_typst_templates.py` updates this section, shipped Host guides and Materials Skills
alongside template changes. Use `--guidance-only --check` to check guidance without source checkouts.
Managed rendering retains its offline, exact-Pack boundary; user-owned Preview documents use
the external Typst compiler.
<!-- canisend:typst-preview:end -->
