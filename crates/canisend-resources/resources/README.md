# CanISend Workspace

This Workspace can contain academic and generic Applications at the same time. Each Application
chooses its own Workflow Pack; the Workspace itself has no mode.

## Start here

1. Install Skills with `canisend --workspace . host setup --host HOST` if needed.
   Select `codex`, `claude`, `antigravity` or `generic` and open this Workspace in your Host.
   Codex and Antigravity share project Skills. Global Skills use `--scope global`.
2. For a standalone CV, give your Agent notes or an existing CV and ask for an editable draft.
   Ask for a PDF to compile it with the external Typst CLI. For managed application work,
   apply the printed MCP registration command or configuration snippet, reconnect and
   use `canisend-application-workflow`.
3. If you have no prepared Profile, ask the Host: "Use canisend-workspace to help me build my
   Profile through conversation. Ask a few questions at a time, show me factual summaries to
   review, and save my progress." You can start before choosing an opportunity or Application.
   The Host keeps editable drafts in `inputs/profile-interview/` by default, separates uncertain
   details and future intentions, and reads those drafts when you resume. Without file tools,
   it provides copyable text. Review the Profile before importing it with the required consent.
   If you already have material, review and import your own Typst, Markdown, text, or JSON
   Profile Source through the CLI or Host. `profile/profile-example.typ` is a fictional example;
   see `canisend profile-source import --help`.
4. Select a Workflow Pack and create an Application; see `canisend application create --help`.
   The files in `examples/generic-v4/` are fictional intake references.
5. For standalone Typst authoring, use the pinned `@preview` imports and CV, cover-letter and
   statement examples in `canisend-materials`. The external Typst compiler resolves and caches
   those packages; no template repository checkout is needed. CanISend-managed Deliverables
   use their exact Pack's embedded templates through structured drafts and guarded export.
   The desktop App is not required.

Importing a Profile Source does not confirm Evidence or associate it with an Application.
The Host guides those guarded steps after you choose an Application. Workspace backup preserves
imported Profile Sources; keep a separate copy of unfinished interview drafts.

`canisend.toml` and `.canisend/` are authoritative. The `applications/`, `jobs/`, and `agent/`
projection folders start empty and are populated by CanISend operations; do not add private
material there as a substitute for importing a Profile Source.

After a CLI upgrade, run `canisend --workspace . workspace upgrade` to refresh installed project
Skills and their template guidance, then reconnect the Host. Global Skills use scoped `host setup`.
Files initially copied into `templates/` are snapshots; an upgrade preserves user-edited copies.
