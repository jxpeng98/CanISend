# CanISend

Local-first Rust framework for evidence-bound applications: the kernel owns evidence, consent,
review, export, recovery and audit; declarative workflow Packs supply domain vocabulary and
templates. CLI delivery is current; GUI work and full native release qualification are paused.

- Follow the user's authorized outcome, reuse the current branch and plan, and preserve user changes.
- Keep domain rules in `canisend-app` and `canisend-core`; CLI, MCP and desktop adapters call the
  application facade.
- Preserve evidence, consent, path integrity and recovery controls. Synthetic user responses belong
  only in isolated tests; never answer a real user's consent form.
- [Project control](.trellis/spec/guides/project-control.md) covers authority, integration and
  release; [engineering rules](.trellis/spec/backend/index.md) cover layers, storage, errors and tests.

Run the smallest owning test while working, and `cargo run -p xtask --locked -- source check` before
a contract, resource, CI or release milestone; Fast CI adds formatting, Clippy and the full suite.

<!-- canisend:typst-preview:start -->
## Typst templates

Standalone authoring imports `@preview/modernpro-cv:2.1.2` for CVs and
`@preview/modernpro-coverletter:1.0.3` for cover letters and statements. See the
[template guide](docs/guides/typst-templates.md) for APIs and upgrade instructions.
Keep these pins aligned with `release/modernpro-sources.json` and the embedded template contract.
`scripts/sync_typst_templates.py` updates this section, shipped Host guides and Materials Skills
alongside template changes. Use `--guidance-only --check` to check guidance without source checkouts.
Managed rendering retains its offline, exact-Pack boundary; user-owned Preview documents use
the external Typst compiler.
<!-- canisend:typst-preview:end -->
