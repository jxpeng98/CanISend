# Agent integration

CLI/MCP and external Hosts are the primary direction under [ADR-RN-0023](../architecture/rust-native/decisions/0023-prioritize-cli-first-local-agent-workflows.md).
The embedded-client section documents retained experimental source; unfinished R2-R6 work is deferred
and private embedded MCP remains disabled.

CanISend owns validation, Pack identity, revisions, consent, storage, review, rendering, recovery,
and audit state. Codex, Claude Code, Antigravity, or another Agent host owns conversation and
bounded semantic reasoning. A host must never edit `.canisend`, SQLite, immutable Blobs, or managed
projections.

## Clean v4 boundary

Alpha.7 and later host resources require `canisend.workspace/v4` and `canisend.agent/v4`. One
Workspace can contain academic, generic, or other Pack-bound Applications together. Select one
exact Application and preserve its Pack ID, Pack version, Pack digest, revision, and snapshot
digest; never select a Workspace mode.

Earlier Skills, protocol requests, command aliases, and host-resource layouts are unsupported.
CanISend detects those resources before installation and returns clean-install guidance without
modifying either the old files or authoritative Workspace state.

## Build a Profile from conversation

No existing CV or source file is required to start. After connecting your Host,
ask it to use `canisend-workspace`, for example:

> I have no prepared CV or Profile. Help me build one through conversation for
> research and teaching applications. Ask a few questions at a time, show me the
> factual summaries to correct, save my progress and keep uncertain details separate.

The Host starts with your goals and career stage, then explores relevant experiences.
You can skip a module, leave an answer uncertain, or pause and resume later. It should
ask for your role, actions and outcomes rather than infer achievements from a title.
A specific opportunity or Application is not needed for this interview.

The Host saves editable `interview.md` and `profile.md` in your chosen directory;
the default is `inputs/profile-interview/` beneath the Workspace. The interview
records proposed facts, corrections, gaps and next questions. The Profile contains
your confirmed factual summaries and separately labeled future intentions. A
confirmed self-report is not an externally verified credential. Without Host file
tools, you receive copyable text; saved progress is not implied.

Review the Profile before import. The Host then uses the existing Profile Source
import operation with the required file-access consent and records the returned
Source reference. When you select an Application, it asks only for relevant gaps,
explicitly associates the source and confirms source-spanned Evidence through the
normal guarded operations before drafting. Imported or draft Profiles do not
automatically grant access to every Application or become confirmed Evidence.

These editable drafts are ordinary user files; they are not managed projections
or canonical Workspace state. Workspace backup preserves imported Profile Sources,
not unfinished interview files. After an imported fact changes, a new reviewed
source and reconciliation of affected Evidence/associations are needed; a new
import does not replace earlier links automatically.

## Install the v4 host resources

CLI initialization with Host setup installs five version-matched Skills from one
embedded, integrity-checked source:

| Skill | Canonical Agent v4 tasks |
| --- | --- |
| `canisend-application-workflow` | End-to-end orchestration and resumption over the existing tasks |
| `canisend-workspace` | orientation, Profile interview/Evidence, Application creation, recovery |
| `canisend-intake` | Source intake and Requirements |
| `canisend-materials` | fit/Plan, Deliverable drafting and job-specific résumé and letter writing |
| `canisend-review-export` | recruiter feedback on standalone drafts, managed review and local export |

Select the model in your Host. The same five Skills work across model versions.

| CLI host | Project Skills | User Skills | Connect to CanISend |
| --- | --- | --- | --- |
| `codex` | `.agents/skills/` | `~/.agents/skills/` | Apply the printed Codex config or registration command |
| `claude` (Claude Code) | `.claude/skills/` | `~/.claude/skills/` | Run the printed registration command from the workspace |
| `antigravity` | `.agents/skills/` | `~/.gemini/config/skills/` | Merge the printed server entry into the workspace's `.agents/mcp_config.json` and reconnect |
| `generic` | `skills/` | `~/skills/` | Point the Host at the installed Skills and use the printed stdio command and arguments in its MCP settings |

Codex and Antigravity share the project files and a single manifest at `.agents/canisend-agent-v4.json`.
Setup or upgrade from either refreshes both. Removing either project installation removes
the shared Skills. Their global installations are independent. A generic Host can read
`skills/canisend-materials/SKILL.md` explicitly if it lacks automatic Skill discovery.
Standalone editing requires local file tools. Managed reads and writes requiring native
consent need an MCP client with form elicitation. On a client without forms, those operations
stop. See the [Codex](https://learn.chatgpt.com/docs/build-skills),
[Claude Code](https://code.claude.com/docs/en/skills) and
[Antigravity](https://antigravity.google/docs/skills) discovery rules.

In Antigravity, open `/mcp` in the workspace session and inspect the server. The installed
CLI's `agy mcp list` can show only user-level registrations. For an explicitly user-wide
registration, `agy mcp add canisend -- /absolute/path/to/canisend --workspace /absolute/path/to/workspace mcp serve`
binds that server name to one workspace across projects. [Antigravity MCP setup](https://antigravity.google/docs/mcp)

Install and update are idempotent within v4. CanISend replaces only bytes recorded by the current
manifest, refuses user-modified or unmanaged paths, and performs a complete digest preflight before
uninstalling. Host setup never writes inside `.canisend`.

The Materials Skill owns the exact Typst Preview versions and CV, cover-letter and statement APIs.
Bundled Host guides link to that Skill instead of copying version pins
or examples. See the [template guide](typst-templates.md). After replacing the CLI,
`workspace upgrade` refreshes project Skills and their template instructions; reconnect the Host
and reread the installed Skill before continuing. With no installed project Skills, use
`workspace upgrade --host HOST` to install the selected Host's resources. Setup and upgrade
preserve user-owned `AGENTS.md` and `CLAUDE.md` files. Global Skills require scoped `host setup`.

When a user selects Codex or Claude in the App's **Create workspace** dialog, CanISend can safely
create the complete project-local setup because the destination is required to be new or empty.
It writes `.codex/config.toml` or `.mcp.json` with the exact version-matched desktop executable and
installs the corresponding Skills in the same rollback boundary as Workspace registration. It
uses create-new semantics and never overwrites or merges a host file. Selecting no host creates an
App-only Workspace; host resources can be installed later.

The standalone CLI provides the same setup path without opening the App. `setup` installs the
managed Skills and returns the MCP configuration snippet and an available registration command. It does
not merge host configuration automatically:

```console
canisend --workspace /absolute/path/to/workspace host setup --host codex --json
canisend --workspace /absolute/path/to/workspace host setup --host claude --json
canisend --workspace /absolute/path/to/workspace host status --host codex --json
```

These commands default to `--scope project`, which installs under the Workspace. Use the same
explicit `--scope global` on setup, status, and removal to manage the current user's installation:

```console
canisend --workspace /absolute/path/to/workspace host setup --host codex --scope global --json
canisend --workspace /absolute/path/to/workspace host status --host codex --scope global --json
canisend --workspace /absolute/path/to/workspace host remove --host codex --scope global --json
```

By default the MCP guidance uses the currently running CanISend executable. A packaged or renamed
binary can be selected explicitly with `--executable /absolute/path/to/canisend`. To remove only
unchanged, manifest-owned Skills while preserving the host's MCP entry:

```console
canisend --workspace /absolute/path/to/workspace host remove --host codex --json
```

## Connect the MCP adapter

### First-use permission guidance

On binaries whose `host setup --help` lists `--guided`, use a real terminal:

```console
canisend --workspace /absolute/path/to/workspace host setup --host codex --guided
```

The dialogue explains the boundaries before installing Skills and defaults to **strict**.
It selects a proposed Host policy, not product consent. For noninteractive setup or inspection:

```console
canisend --workspace /absolute/path/to/workspace host setup --host codex --permission-profile guarded --json
canisend --workspace /absolute/path/to/workspace host status --host codex --permission-profile guarded --json
```

`strict` retains the existing Codex `writes` configuration. `guarded` is opt-in and Codex-only:
it limits `enabled_tools` to this binary's exact catalog and proposes `auto` for its known guarded
write tools. CanISend's own native forms, preview/revision/token checks and sensitive boundaries
remain unchanged. The two Host settings are described in the
[Codex MCP configuration reference](https://learn.chatgpt.com/docs/extend/mcp).
Host/admin policy may still prompt or refuse; this is not a promise of unattended execution.

Review the returned `configuration_snippet` and merge only the `canisend` server entry into the
Workspace's `.codex/config.toml`; do not replace unrelated servers or security settings. Guarded
setup returns no registration command because `codex mcp add` alone does not apply this policy.
For strict setup, its registration command configures transport only: review the snippet to apply
the proposed policy. If changing an existing guarded setup back to strict, remove its CanISend
per-tool approval overrides and `enabled_tools` after reviewing the default `writes` policy;
merging a top-level default alone does not undo overrides. Reconnect after changes. Project
settings require a trusted project. `--scope global` controls Skills only, not MCP configuration.

`data.mcp.permission_plan` groups body-free inspection, work under a live grant, decisions that
still ask, and authority setup never grants. `grants_consent` and
`data.effective_permissions_verified` are false: setup/status do not inspect effective Host policy,
private bodies or active MCP grants. Repeat `--permission-profile` when inspecting a proposed plan;
an omitted profile always means strict, not detection of a previously selected profile.
`--guided` rejects JSON, piped/non-terminal sessions and unsupported Hosts before installing Skills.

The five managed Skills already provide persistent Agent guidance, including permission boundaries;
setup leaves any user `AGENTS.md` unchanged. No token, private content or durable authorization is
written into instructions. Only a real native form response can create the optional session grant.

### Native confirmation and session grants

The CLI-first source requires MCP form elicitation for guarded commits and requested private
reads/exports. The Host presents server forms to the user and forwards their actual responses.
Eligible forms offer **Auto approve routine work for this application for up to 60 minutes**,
unchecked by default. Selecting it allows routine work in this connection without repeated forms;
the server's allowlist decides which operations qualify. A model argument or Host tool allowlist
cannot enable it. Real Codex/other Host acceptance remains a separate LF-C05 gate.

At commit, CanISend retrieves the exact preview from its current process-local Broker, checks the
Application/Pack/revision/digest binding, then checks the user's standing grant or requests a
native form through `elicitation/create`. One form combines the exact operation's read and write
permissions. Profile/Evidence forms can include the selected Profile Source in Auto approval;
its later reads, confirmed facts and links for this Application then run without further prompts.
Other Sources need their own grant, and exports still ask. An accepted `{"confirm": true}` grants only the current request;
the optional `auto_approve: true` response enables delegation. Decline, cancel, malformed response, transport
failure, a two-minute response timeout or missing form capability refuses it. A refused commit
uses the existing token cancellation path. Commit rechecks canonical state after confirmation;
concurrent edits, expiry, replay and process restart never turn a previous preview into authority.
Tokens must not be handed to another Host session. Resume canonical records and preview again.

Auto approval expires after 60 minutes and clears on scope change or denial,
explicit cancellation or reconnect. To return to individual prompts, ask the Host to cancel a
pending preview with `request_confirmation: false`, or reconnect. Tool-result
`_meta["canisend/approval"]` reports the mode, scope, granted `profile_sources` and remaining time.
Invalid/stale previews remain unusable but do not erase a valid standing grant. Hosts should continue
within the grant without adding conversational approval prompts; missing facts still need the
user's input. See the [exact scope and exclusions](../contracts/agent-v4.md#mcp-confirmation-requests).

The protocol and packaged smokes use explicitly synthetic confirmation peers. Their passing
results do not establish human approval, actual Host behavior or a qualified release artifact.

The native binary serves MCP `2025-11-25` over stdio and does not require the App to be open:

```console
canisend --workspace /absolute/path/to/workspace mcp serve
```

The pending R2 source also supports a server bound to one existing Application (not yet a qualified
released-binary capability):

```console
canisend --workspace /absolute/path/to/workspace mcp serve --application APPLICATION_ID
```

An empty or unknown binding fails before MCP startup. Every Application-ID tool rejects a different
Application. Bound sessions reject Workspace status/check, Application discovery, profile-source
listing, and profile/evidence association listing because these can expose Workspace-wide results.
The 36-tool catalog stays stable; unavailable calls return an error. Omitting the flag preserves the
existing external-host behavior. Binding grants no private-read/provider-send consent or commit
approval and does not qualify the embedded provider's isolation.


Apply any `registration_command` returned by `host setup` in a user-reviewed terminal, then review
its `configuration_snippet` for the proposed policy in the reported `configuration_target`. A
snippet-only setup needs no registration command. Then run the returned
`verification_command`. This explicit boundary prevents CanISend from overwriting unrelated host
servers or user policy. This manual merge rule applies to standalone CLI setup and existing
Workspaces; only the App's atomic new-or-empty Workspace bootstrap creates a project file directly.

Codex project configuration:

```toml
[mcp_servers.canisend]
command = "/absolute/path/to/canisend"
args = ["--workspace", "/absolute/path/to/workspace", "mcp", "serve"]
enabled = true
default_tools_approval_mode = "writes"
```

Claude Code project configuration:

```json
{
  "mcpServers": {
    "canisend": {
      "type": "stdio",
      "command": "/absolute/path/to/canisend",
      "args": ["--workspace", "/absolute/path/to/workspace", "mcp", "serve"]
    }
  }
}
```

Claude Desktop chat uses the same `mcpServers.canisend` JSON entry, but reads it from the
user-level `claude_desktop_config.json` rather than the project's `.mcp.json`. Merge only that
entry through **Settings > Developer > Edit Config**, then choose **Developer > Reload MCP
Configuration**. CanISend does not rewrite this user-global file or unrelated Desktop servers.
Claude Desktop is an MCP client; the project-local `.claude/skills` resources remain the Claude
Code workflow surface.

List tools at the start of every session. The current clean-v4 MCP adapter exposes these
read operations:

- `canisend_workspace_status`;
- `canisend_workspace_check`;
- `canisend_application_list`;
- `canisend_application_show`;
- `canisend_requirement_list`;
- `canisend_requirement_show`;
- `canisend_plan_show`;
- `canisend_deliverable_list`;
- `canisend_deliverable_show`;
- `canisend_export_list`;
- `canisend_export_show`;
- `canisend_profile_source_list`;
- `canisend_profile_association_list`; and
- `canisend_evidence_association_list`.

Read-only annotations do not imply public or body-free data: Application models and Requirement
text can contain private context. An embedded host must establish explicit private-context consent
before exposing these results to a provider.

Requirement, Plan, and Deliverable responses include the exact Application, Pack, revision, and
snapshot digest. Deliverable list/show return metadata and content references only; reading a
Deliverable body remains a separate consented audit or review operation.

Private Deliverable bodies are available only through consented `canisend_deliverable_audit` or
`canisend_review_inspect` calls.

It exposes thirteen guarded mutation pairs:

- `canisend_profile_association_preview` → `canisend_profile_association_commit`; and
- `canisend_evidence_association_preview` → `canisend_evidence_association_commit`;
- `canisend_requirement_extract_preview` → `canisend_requirement_extract_commit`;
- `canisend_requirement_revise_preview` → `canisend_requirement_revise_commit`;
- `canisend_source_revise_preview` → `canisend_source_revise_commit`;
- `canisend_evidence_confirm_preview` → `canisend_evidence_confirm_commit`;
- `canisend_requirement_confirm_preview` → `canisend_requirement_confirm_commit`;
- `canisend_plan_propose_preview` → `canisend_plan_propose_commit`;
- `canisend_plan_confirm_preview` → `canisend_plan_confirm_commit`;
- `canisend_deliverable_draft_preview` → `canisend_deliverable_draft_commit`; and
- `canisend_deliverable_revise_preview` → `canisend_deliverable_revise_commit`;
- `canisend_review_disposition_preview` → `canisend_review_disposition_commit`; and
- `canisend_export_prepare_preview` → `canisend_export_prepare_commit`.

Requirement extraction accepts only Pack-qualified candidates whose statements equal exact UTF-8
spans in one current Source revision already associated with the selected Application. It appends
new proposals, rejects duplicate spans, and never deletes persisted Requirements. Local-file and
text-PDF Sources require explicit private-read consent for both preview and commit.

Profile Source bodies remain in local Workspace authority. A user can import a reviewed source
without the App through `canisend profile-source import`; `private-local` input requires the
explicit `--confirm-private-read` flag. Both CLI listing and the MCP tool return IDs, revisions,
digests, kinds, and privacy metadata without returning original or normalized body text.
The two association-list tools require one exact Application ID and distinguish Workspace
candidates from explicit links. They do not imply consent or create an association. A preview
validates the exact current resource revision and returns a CSPRNG `apv1_` token, preview digest,
expiry, and private-read requirement without mutating Workspace authority. Commit requires that
same Application, Pack, revision, digest, token, `request_confirmation: true`, an accepted form, and any required private
read consent. Denial, wrong context, malformed binding, expiry, and successful commit consume the
token; replay fails without mutation. Only explicitly classified transient I/O or database failures
restore the same still-valid token.

Direct CLI preview/commit for these guarded operations is intentionally absent: independent CLI
processes cannot share the in-memory single-use Broker safely. Headless Agent writes use one
running `mcp serve` session; CLI retains the equivalent body-free list/read operations until a
separately designed durable approval authority exists.

Do not infer that an operation from the canonical registry is callable when it is absent from the
runtime tool list. Use a native CLI operation only when it exposes the same operation ID, or stop
with the missing capability as a blocker.

## Canonical task sequence

Orientation is read-only and follows `orient -> verify`. Every mutation follows:

```text
orient -> propose -> preview -> approve -> commit -> verify
```

The proposal and preview bind the exact Workspace, Application, Pack, revision, snapshot, schema,
operation, candidate digest, required consents, and expiry. Authorization comes from the user's
individual form or applicable standing grant. Commit binds the exact preview digest and consumes
one opaque, process-bounded token. Expiry, replay, stale
revision, wrong Pack, denied consent, or host restart requires a fresh orientation and preview.

The canonical task model, operation registry, seven schemas, two examples, host guide, and Skills
ship in the Agent v4 export pack. The Codex pack has 22 files; Claude and generic-host packs have
17 because OpenAI UI metadata is Codex-specific.

## Revise an exported application

Read `canisend_application_show` first. Keep the exact Application and Pack binding.
Use the preview/commit pairs above, with the current revision for each new preview.

1. For an interpretation change use `requirement_revise`. To replace pasted text linked
   exclusively to this Application, use `source_revise` with the current Source reference,
   replacement text and a map from **every** linked Requirement ID to its replacement
   fields and UTF-8 byte spans. Shared, file and URL Sources and changing the set of
   Requirement IDs are outside this route. An `unchanged` preview needs no commit.
2. Revisit proposed Requirements. If the Plan is stale, reassess fit, propose a replacement
   with the existing material kinds and counts, then confirm it before revising materials.
3. Use `deliverable_revise` for each stale ID, keeping supported Evidence references.
   For a CV and letter, take the revision returned by the first edit into the second.
   Inspect the entire current set with private-read consent before a new review disposition.
4. Request fresh export consent for a new directory. Verify the manifest and files with
   `export_show` against the approved snapshot. Retain earlier directories as history.

After a lost response, restart or conflict, read the Application again. Compare the Source
revision and digest, Requirement states and downstream references. If delivery may have
finished, list and verify exports too. Preview only work still outstanding. Never reuse a
token from an earlier connection.

## User-only boundaries

An Agent may propose Requirements, Evidence relationships, Plans, Deliverables, and review
findings, and perform routine decisions under the user's optional Auto approval grant. The user
retains control over delegation and Source selection, provider/network access, exports,
final artifact acceptance and submission outside CanISend. No tool, Skill, receipt, export, or readiness state authorizes login,
upload, portal automation, or submission. Every export receipt confirms that
`submission_performed` is `false`.

See [Agent v4](../contracts/agent-v4.md) and
[Privacy and consent](privacy-and-consent.md).

## Embedded Codex sign-in

The Agent page's in-App mode uses a dedicated Codex configuration and a separate ChatGPT sign-in.
Select **Sign in to Codex**, complete Codex's browser flow, then confirm provider sending before
starting a new conversation. The login request expires after five minutes; retry the button if it
fails. An external Codex login does not sign in this embedded client. Sessions previously created in
the external configuration require a new conversation; they are not copied into the new directory.

The desktop sets a dedicated user directory and `CODEX_HOME` only for its child processes. Login
and App Server use the same `agent-runtime/codex-isolated-v1/provider` directory alongside the
App-local session registry, outside user Workspaces. Codex stores and refreshes credentials there;
CanISend does not read, copy, export, or include them in Workspace backups. Session cleanup preserves
provider-owned login/history. Raw login output is discarded. External handoff keeps its existing
configuration. Managed system policy still applies; the separate directory does not override it.

This local source slice is qualified against Codex CLI 0.152.0 on macOS arm64 fixtures only. The
real browser sign-in, effective managed configuration, and complete private-tool consent flow still
require verification. Private embedded MCP remains disabled until those gates pass. The supported
provider mechanisms are documented in [Codex authentication](https://learn.chatgpt.com/docs/auth)
and the [configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference).
