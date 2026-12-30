# Prepare your first application

After [installation](installation.md), choose a private folder and your AI Host.
With the current testing CLI, run this once for a new workspace.

```sh
canisend -w ./applications ws init --host codex
```

Replace `codex` with `claude`, `antigravity` or `generic` as needed. Open `./applications`
in your Host. For a managed application, follow the printed registration command or
configuration from that folder and reconnect. Setup alone grants no consent. Use
`canisend host status --host codex` inside the folder with your chosen Host for details.

**Already set up?** Open the original folder and run `canisend app list`. If your Host
shows different applications, compare `canisend ws status` with the workspace ID your Host
reads via `canisend_workspace_status`. Stop if they differ. Update any old relative path
in the Host's CanISend entry using the full path from `host status`, then reconnect and
check again before sharing private materials.

## Ask for the result you need

Share the instructions and any notes, CV or draft you want the Host to use. Try this
request in your own language.

> Use CanISend to prepare the documents in this brief from my notes. Flag missing facts and show me the drafts.

| Situation | Example request |
| --- | --- |
| Academic job | “Use the advert and my CV. Draft the required statements and letter, checking dates and roles across the set.” |
| Industry job | “Tailor my résumé to this posting. Tell me which requirements my examples leave unclear.” |
| Grant | “Draft the project narrative and budget note. Flag any cost that needs a source.” |
| Admission | “Use my project notes for the personal statement and explain what belongs in the portfolio.” |
| Tender | “Map each mandatory criterion to the proposal or compliance note. Flag unsupported claims.” |
| Internal review | “Prepare the case for promotion and a chronology. Separate my contributions from the team's.” |

**Only have the instructions?** Ask for the required files, limits and strongest examples
to gather. **No records yet?** Start with one project and a [short interview](agent-integration.md#build-a-profile-from-conversation).
**Already have drafts?** Ask for feedback only to leave files unchanged.

For a full set, check the proposed files and gaps, then review the drafts. When ready,
ask for verified local PDFs. You control private access and export. CanISend never
submits for you. To resume, name the application in the same folder. The
[CLI reference](cli-reference.md) explains how to check progress and revise it.

### Try a short application without personal files

In a practice folder, start with this fictional brief.

> The River Fund requires a 300-word project narrative and a one-page budget note.
> Funding is capped at £500. What do I need to prepare? Give me a checklist first.

Look for both files, their limits and a question about the project. Then add a few facts.

> I scheduled four pilot workshops. We expect 30 people in total. The venue quoted
> £80 per workshop. Printing costs are unknown. Draft both documents and flag gaps.

Check that attendance is a forecast, venue hire totals £320 and printing stays unpriced.
Try closing the conversation and asking to continue the saved River Fund application.
If a figure changes, correct it once and review both files. When you authorize a local
export, ask for the exact PDF paths. In `canisend export list -a ID --text`, use the
directory under **Current snapshot**. Get the application ID from `canisend app list`.

## Start with just a CV

Use the same folder and Skills. Supply your notes or existing CV and ask your Host.

> Use my attached notes to draft a one-page English CV. Save an editable source and a PDF.
> Keep my dates and roles as supplied and flag anything I should check.

The Agent can draft a standalone CV immediately. PDF authoring uses the external Typst CLI.
For a CV tied to an Application, connect MCP using the printed setup instructions and continue
with the selected Pack's evidence, review and local export workflow.

## Apply for an industry role

Give the Agent the job description, your current CV and any notes it may use. For example:

> I'm applying for this operations role after coordinating a research lab. Tailor my CV and
> cover letter to the posting. Read both as a recruiter: which requirement is evidenced,
> which example is buried, and what should I clarify or cut? Apply the changes my notes support.

With only the posting, ask which evidence to gather first. With drafts already written,
ask for a recruiter review alone to get prioritized edits without changing your files.
For a managed application, the Generic Pack supports a primary résumé and a supporting letter.

For example, suppose the posting calls for weekly scheduling and supplier handoffs, requires
written Spanish and lists SAP as preferred. The applicant reconciled bookings for three lab
teams, sent the weekly schedule and flagged mismatches between packing slips and orders.
Their manager handled vendor follow-up.

| Where | What to do with those facts |
| --- | --- |
| CV, first experience bullet | “Reconciled conflicting equipment bookings for three lab teams and circulated the weekly schedule.” |
| Cover letter | “When a packing slip did not match the order, I flagged the discrepancy to the lab manager, who handled vendor follow-up. I would bring that attention to handoffs to your operations team.” |
| Recruiter review | Keep the scheduling example prominent. Verify written Spanish before claiming it. Ask whether the applicant personally handled any suppliers. Leave SAP off the CV if unused, and shorten unrelated poster presentations. |

## Optional CLI walkthrough

The steps below show the underlying commands using a **separate example workspace**.
Skip them if you are already working in your Host. Check your installed version before
starting. Native downloads and testing releases may expose different options.
Successful local exports report `submission_performed: false`.

## 1. Verify the binary and initialize once

```console
canisend version --json
canisend doctor --json
canisend --workspace ./my-applications workspace init --json
canisend --workspace ./my-applications workspace status --json
```

Initialization creates a neutral `canisend.workspace/v4` authority. It creates no Profile,
private body, Application, or academic/generic mode. A Workspace may contain any number of
Applications, but each Application owns one exact Pack ID, version, and content digest.

## 2. Create a generic Application

Save a reviewed, bounded candidate as `generic.json`:

```json
{
  "title": "Community programme application",
  "opportunity_metadata": {
    "organization": { "type": "short-text", "value": "Example Foundation" }
  },
  "application_metadata": {},
  "source_text": "Applicants must provide a reviewed project narrative.",
  "requirements": [
    {
      "category": "format",
      "statement": "Applicants must provide a reviewed project narrative.",
      "priority": "mandatory",
      "start_byte": 0,
      "end_byte": 53
    }
  ]
}
```

Create it with the exact built-in Pack:

```console
canisend --workspace ./my-applications application create \
  --pack org.canisend.generic-application \
  --candidate ./generic.json --json
```

The Generic Pack supports professional roles, grants and fellowships, admissions, tenders and
proposals, internal dossiers, and other evidence-bound submissions. Pack metadata and
Deliverable kinds describe the domain; the kernel remains neutral.

## 3. Create an academic Application in the same Workspace

Save an academic candidate as `academic.json`:

```json
{
  "title": "Research fellowship",
  "opportunity_metadata": {
    "institution": { "type": "short-text", "value": "Example University" }
  },
  "application_metadata": {},
  "source_text": "Applicants must provide an academic CV.",
  "requirements": [
    {
      "category": "qualification",
      "statement": "Applicants must provide an academic CV.",
      "priority": "mandatory",
      "start_byte": 0,
      "end_byte": 39
    }
  ]
}
```

```console
canisend --workspace ./my-applications application create \
  --pack org.canisend.academic-job \
  --candidate ./academic.json --json
canisend --workspace ./my-applications application list --json
```

The list must contain both exact Pack identities. Creating, archiving, or changing either
Application does not relabel or clear the other.

## 4. Add minimum shared data

Import a reviewed Profile Source. Private-local files require explicit read consent:

If you have no prepared file, connect your Host in steps 5–6 and ask
`canisend-workspace` to build your Profile through conversation. You can skip the
example Applications in step 3 when you only need a reusable Profile. The
[Profile interview](./agent-integration.md#build-a-profile-from-conversation)
keeps editable drafts, confirmed facts and unanswered questions, so you can pause
and resume. Import the reviewed `profile.md` when ready:

```console
canisend --workspace ./my-applications profile-source import ./profile.md \
  --sensitivity private-local --confirm-private-read --json
canisend --workspace ./my-applications profile-source list --json
```

The list receipt is body-free. A Profile Source or Evidence record is not visible to an
Application merely because it exists in the same Workspace. Use the Application-scoped
association lists, then review and commit an exact association through one MCP session:

```console
canisend --workspace ./my-applications profile association list \
  --application APPLICATION_ID --json
canisend --workspace ./my-applications evidence association list \
  --application APPLICATION_ID --json
```

## 5. Install new Agent v4 host resources

Codex, Claude Code and Antigravity use the same bundled Skills and MCP operation registry:

```console
canisend --workspace ./my-applications host setup --host codex --json
canisend --workspace ./my-applications host status --host codex --json
canisend --workspace ./my-applications host setup --host claude --json
canisend --workspace ./my-applications host status --host claude --json
```

Setup installs only manifest-owned v4 Skills and returns deterministic MCP registration guidance.
Project scope is the default. Add the same `--scope global` to setup, status, and removal when the
current user should share the managed Skills across Workspaces.
It does not silently edit the host's global configuration. Claude Desktop chat can use the same
Claude stdio entry through its separate user-level config, without treating Desktop as a Skills
installation target. See [Agent integration](agent-integration.md) for the exact registration
snippets and tool sequence.

## 6. Continue through one guarded MCP session

The standalone CLI provides initialization, recovery, host management, basic data, and body-free
Application reads. Independent CLI processes do not exchange in-memory approval tokens. Keep one
MCP stdio process alive for guarded mutations:

```console
canisend --workspace ./my-applications mcp serve
```

For each selected Application, the canonical flow is:

```text
orient -> propose -> preview -> approve -> commit -> verify
```

Use `requirement.extract`, `requirement.confirm`, `plan.propose`, `plan.confirm`,
`deliverable.draft`, `deliverable.audit`, review, and export operations with the exact Workspace,
Application, Pack, revision, snapshot digest, preview token, and required consent. A denied,
expired, replayed, stale, or wrong-context token fails without mutation. The App may be closed;
reopening it reads the same SQLite authority and receipts.

## 7. Check, back up, and restore

```console
canisend --workspace ./my-applications workspace check --json
canisend --workspace ./my-applications workspace backup \
  ./my-applications-backup --json
canisend workspace restore ./my-applications-backup \
  ./my-applications-restored --json
canisend --workspace ./my-applications-restored workspace check --json
```

Backup and restore preserve both Application Pack bindings, immutable Blobs, explicit
associations, audit history, and revisions. Restore always targets a new or empty directory.

## Unsupported legacy boundary

Alpha.7 does not support Alpha.6-or-earlier Skills, Agent v2/v3 requests, job-specific aliases,
host-resource layouts, or Workspace v2/v3 migration. Unsupported inputs fail before mutation and
direct the user to initialize a clean Workspace v4. Historical tagged release documentation
remains available for reproducing the corresponding public checkpoint.
