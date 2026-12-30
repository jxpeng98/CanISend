# CanISend 1.0.0-beta.15

This local CLI candidate is unpublished. The [registry record](../RELEASE.md#beta14-registry-publication)
identifies the packages currently available on npm `next`, Cargo and PyPI.

## Highlights

- **Start with a brief.** Ask for a checklist or a set of drafts. Run `canisend app list`
  in the original folder to resume. If an older Host entry uses a relative workspace
  path, update it using `canisend host status --host codex` with your Host and reconnect.
- **Review changes across the set.** After a correction, `app show` points to the next
  step. With permission, `review show --text` displays paragraphs and citation counts.
  Use `export list --text` to distinguish current PDFs from earlier versions. Add
  `-a ID` to select your application.
- **Update HTML imports.** This build includes html2text 0.17.5 for RUSTSEC-2026-0736.
- **Resume an existing Application.** Approvals and exports use the original Pack ID,
  version and digest after an upgrade. New academic Applications still use Pack 1.0.4.
- **Resolve conflicting names.** Approval and export stop if `candidate-name`, `name` and
  `applicant-name` disagree in an academic document. Check the evidence, keep the confirmed
  `candidate-name` and remove conflicting aliases. Review the revised draft before exporting.
- **Check the rendered text.** Managed PDFs use CanISend Han for common Simplified Chinese
  characters offline. If no embedded font can display a character, rendering stops and
  reports the page. Review the spelling with the applicant before making any change.
- **Keep long CV lists complete.** In standalone files using ModernPro CV 2.2.0, add the
  [pagination helper](../docs/guides/typst-templates.md) and change long `#entry(` calls
  to `#flowing-entry(`. Check the number and order of items in the PDF. An upgrade leaves
  user-authored files unchanged.
- **Check standalone Typst packages.** Run `typst --version` first. ModernPro CV 2.2.0 and
  cover letter 1.1.0 require Typst 0.15.0 or later. For an unavailable `@preview` package,
  verify the exact `@local` version and entry file digest before compiling a temporary copy.
  Template synchronization also checks source files against their Git commit.
- **Use the bound Pack's field rules.** The Materials Skill now reads
  `required_evidence_fields` from that Pack, including `candidate-name` and `email` where required.

The native executable does not require Python, Node.js, an external SQLite library or a Typst
command. The npm launcher requires Node.js. Full native qualification remains paused.

The clean `canisend.workspace/v4` authority is a neutral container. Academic and generic
Applications coexist in one Workspace, and each Application owns its exact Pack ID, version,
digest, revision, and stage state. Shared Profile Sources and Evidence require explicit
Application associations and consent; one Application cannot silently read or invalidate another.

The App can initialize a new v4 Workspace and optionally install integrity-managed Codex, Claude Code and Antigravity
Skills plus project-local MCP guidance. The same initialization, host
setup/status/remove, basic-data import/read, recovery, and MCP stdio entry point remain available
through the standalone CLI when the App is closed or absent.

`canisend.agent/v4` uses one canonical task-resource model and an
`orient -> propose -> preview -> approve -> commit -> verify` sequence. Guarded mutations bind
the exact Workspace, Application, Pack, revision, snapshot digest, preview digest, consent, and
single-use process-local token. Denial, expiry, replay, stale context, wrong Application, or wrong
Pack fails without mutation.

The two built-in Packs share connected URL, pasted-text, local-file, and text-PDF intake plus
Requirement, Plan, Deliverable, review, rendering, export, backup, and recovery rules through the
same Rust application facade. CanISend prepares evidence-bound materials but never submits an application.
It also never logs in or uploads on the user behalf.

## Compatibility

- This development line uses `canisend.workspace/v4`, `canisend.agent/v4`, Agent schema
  version `4.0.0`, and `canisend.agent-host-resources/v4`.
- Earlier Skills, Agent v2/v3 requests, job aliases, host-resource layouts, and
  Workspace v2/v3 files are unsupported. They fail before mutation with clean-v4 guidance.
- It does not migrate Python-era Workspaces or preserve the `0.6.x` Python command tree.
- Rust-native schema migrations are append-only. A binary rejects unsupported or future authority
  before mutation.
- The currently published npm package and PyPI wheels support Apple Silicon macOS and Linux GNU x86_64/arm64.
  Linux arm64 remains registry-testing-only. The paused full release policy declares five CLI
  archive targets and an Apple Silicon desktop; those artifacts require separate qualification.

## Install and verify

For the published packages, follow the [CLI installation guide](../docs/guides/installation.md).
The archive and desktop verification requirements below apply when a full native release resumes.

Download the archive for one supported target together with `SHA256SUMS`, the release manifest, notices, and
stage-required signing evidence. Verify their checksums, GitHub build provenance, manifest identity, and platform
signature before extracting the executable. Follow the
[native release verification guide](https://github.com/jxpeng98/CanISend/blob/main/docs/guides/release-verification.md)
and reject any incomplete or mismatched release unit.

Apple Silicon GUI users must also download the matching macOS GUI qualification JSON. The DMG
record binds its exact image bytes, read-only mount, Applications link, companion hashes, and
nested plus outer ad-hoc signatures. The portable ZIP record additionally binds the packaged CLI
doctor, synthetic workflow, and GUI launch.

The release manifest includes Intel GUI compilation evidence only when required by the validated
release-stage policy. When it is omitted, a separate scheduled workflow checks that development
source still builds in release profile on the Intel runner, but its body-free record cannot
authorize publication or make a native runtime support claim. A required record binds
exact-candidate compile-only evidence without publishing an Intel GUI archive.

The macOS desktop uses ad-hoc signing. Signed standalone macOS and Windows archives use ad-hoc or
self-signed Authenticode integrity signatures when required by their release-stage policy. These
signatures are not publicly trusted publisher identities; Gatekeeper, Unknown Publisher, or
SmartScreen warnings may still occur.

After extraction, run `canisend version --json`, `canisend doctor --json`, and the
[documented quick-start](https://github.com/jxpeng98/CanISend/blob/main/docs/guides/quick-start.md) before using private
application data.

## Upgrade and rollback

Check and back up every important workspace before replacing a binary. Retain the previous
verified archive and its notices. After installing the new executable, run
`canisend -w PATH ws upgrade` to refresh installed project Skills. For global Skills, use
`canisend -w PATH host setup --host HOST --scope global`. Resolve any local edits before
retrying. Run `canisend -w PATH ws check`, then reconnect your Host.

If the new binary has opened a workspace and you need to roll back, restore the pre-upgrade
backup into a new directory and check it with the old binary. There is no in-place database downgrade.
Follow the complete
[upgrade, rollback, and uninstall guide](https://github.com/jxpeng98/CanISend/blob/main/docs/guides/upgrade-and-rollback.md).

## Security and privacy

CanISend enables no telemetry, analytics, crash upload, or background reporting by default. User confirmation remains
authoritative for evidence, criteria, application decisions, review dispositions, exports, and final use. Provider
requests require explicit consent; portal login, upload, and submission are outside the product boundary.

## Known limitations

Read `KNOWN_LIMITATIONS.md` before using real data. Text-based PDFs are supported. Scanned
or image-only PDFs require external OCR and user review. The managed renderer uses only
embedded fonts and templates. CanISend Han covers common Simplified Chinese text, with
limited coverage of rare characters. Standalone Typst files use the external compiler and
its fonts. They do not carry CanISend review or export approval. GUI automation, portal
automation and Linux arm64 archives remain outside the 1.0 release scope.

## Feedback and support

Report reproducible problems through the repository issue templates. Include only sanitized public diagnostic
fields, exact release/target identity, and reproduction steps. Never attach a workspace, backup, application package,
private advert/profile content, provider request, token, certificate, or credential. The 1.0 line has no
service-level agreement or long-term-support commitment; consult the support policy shipped with the repository for
the current version window.
