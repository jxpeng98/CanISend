# Prepare an application with CanISend

Open this folder in your AI Host. Share the instructions and the records you want it to
use. You can start with just one of them. Try this request in your preferred language.

> Use CanISend to prepare the documents in this brief from my notes. Flag missing facts and show me the drafts.

## Choose a starting point

| What you need | What to ask |
| --- | --- |
| A checklist | “Here is the call. What files are required, when are they due and what examples should I gather?” |
| A single document | “Turn these notes into a one-page CV for a design role. Give me an editable copy.” |
| A set of documents | “Use this fellowship call and my CV. Draft the requested files, check them together and ask before exporting local PDFs.” |
| Feedback only | “Compare my drafts with the instructions. Show the three most important changes and leave my files alone.” |
| Help getting started | “I have no CV. Ask me about one relevant project and help me record what I did.” |
| A revision | “Continue my fellowship application. The length limit changed. Update affected documents and keep the earlier export.” |

For a full application, expect a short list of files and gaps, drafts grounded in your
records, then review and local export if requested. You decide what to share and submit.
CanISend never uploads or submits your application.

## Connect and return

- If Skills are missing, run `canisend host setup --host codex` here. Other options are
  `claude`, `antigravity` and `generic`. Codex and Antigravity share project Skills.
  For a global installation add `--scope global`.
- Standalone drafts can start immediately. For PDFs, follow the CV, cover-letter and
  statement examples in `canisend-materials`. They use the external Typst compiler
  and pinned `@preview` imports.
- For managed work, use the MCP command or configuration from setup, reconnect and test a
  native form. Use `canisend host status --host codex` with your chosen Host and scope
  to see the instructions again. Managed PDFs use embedded templates and fonts.
- Return to this folder and name the application. Use `canisend app list` to find its ID
  and `canisend app show -a ID` for progress. Academic and generic applications can share
  a workspace. Each has its own Workflow Pack, evidence links and review history.

## Keep your records safe

Save unfinished Profile interview drafts in `inputs/profile-interview/` and back them up
separately. Review your Profile before importing it. A Profile Source import alone grants
no evidence confirmation or application link. See `canisend profile-source import --help`.
The samples in `profile/profile-example.typ` and `examples/generic-v4/` are fictional.

`canisend.toml` and `.canisend/` are authoritative. The `applications/`, `jobs/`, and `agent/`
projection folders start empty and are populated by CanISend operations; do not add private
material there as a substitute for importing a Profile Source.

After a CLI upgrade, run `canisend --workspace . workspace upgrade` to refresh installed project
Skills and their template guidance, then reconnect the Host. Global Skills use scoped `host setup`.
Files initially copied into `templates/` are snapshots; an upgrade preserves user-edited copies.
