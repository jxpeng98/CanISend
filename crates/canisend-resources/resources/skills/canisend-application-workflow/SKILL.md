---
name: canisend-application-workflow
description: Prepare or resume an application from a brief, notes or drafts. Coordinate tailored documents for jobs, grants, admissions, proposals and internal reviews.
---

# CanISend Application Workflow

## Start with the requested outcome

Use the user's language and document names. Accept a short request plus whatever materials
they have. Read supplied or authorized inputs first. Skip questions the brief or records
already answer. If the goal is unclear, ask what they want to leave with today.

| What the user has or wants | First useful result |
| --- | --- |
| Only a posting, call or instructions | [Intake](../canisend-intake/SKILL.md) lists required files, constraints and the most useful evidence to gather. Give this even if the applicant has no CV. |
| Notes and a request for one file or a tailored CV and letter | [Materials](../canisend-materials/SKILL.md) drafts directly from those notes. Standalone drafts need no Application, Profile import or MCP. |
| Existing drafts and a request for feedback | [Review/export](../canisend-review-export/SKILL.md) gives prioritized edits against the brief. Leave files untouched for feedback alone. |
| No records yet | [Workspace](../canisend-workspace/SKILL.md) asks about one relevant experience. Offer a reusable Profile when helpful. |
| A complete application or a request to continue | Follow the managed steps below. Start with the brief even when facts are missing. |

## Prepare the requested set

1. **Identify the files.** Use Workspace's operating rules and current CLI/MCP schemas.
   For ongoing work, locate the exact Application and Pack from canonical state. Clarify
   ambiguous matches before reading private content. For new work, explain the proposed
   Pack in ordinary terms and bind it explicitly at creation. Keep IDs and JSON internal.
2. **Show a short plan.** Have Intake identify required files, deadline, language, length
   and format where specified. For each file give its purpose, strongest support and
   material gap in one line. Distinguish optional items and flag any mismatch with the
   verified Pack catalog before promising delivery. Group only blocking questions, up to
   three at once. Keep working on supported parts within the user's authorization.
3. **Draft together.** Use Workspace for reviewed records, confirmed Evidence and explicit
   links. Use Materials for the proceed or hold decision and the complete confirmed Plan.
   On hold, explain what would unblock drafting. Reuse supported facts consistently and
   give each document a distinct job. A CV can show scope while a letter develops one
   decision. A proposal can describe the work while a budget note explains its costs.
4. **Return what was requested.** Stop at drafts for a draft request. For managed delivery,
   use Review/export to check the set against the brief, verify approvals and obtain fresh
   export consent. Report actual files and paths, outstanding checks and the next action
   if one remains. Keep gaps visible. Never submit.

Give the user the result of each meaningful decision. Skip tool-by-tool narration, extra
permission questions already covered by a live grant and repeated interviews. Only the
user answers native forms. A missing capability or denied operation stays blocked.

## Resume or correct

When correcting an exported Application, keep its ID and exact Pack. After a lost reply or
conflicting edit, read the current snapshot first. Discard obsolete previews and resume
at the first unmet step. An unchanged correction needs no commit.

1. Route corrected text or interpretation to Intake. Revisit proposed Requirements only.
2. Have Materials rebuild and confirm a stale Plan, then revise each stale document by ID.
   Use the latest Application revision after each commit. Preserve unaffected Evidence.
3. Have Review/export inspect the complete current set and obtain a new disposition.
   Request fresh export consent for a new destination. Verify the manifest against the
   approved revision and snapshot digest. Keep earlier exports as history.

For a material set, the Host can use an available local worker to draft candidate text or
check coverage while the lead agent reconciles claims across documents. Give workers only
inputs within the granted read scope. Keep previews, consent and commits in the owning
session. For existing local tasks, read their metadata before duplicating effort. Supported
worker handoff carries candidate references, not approval tokens. The reviewer binds the
exact task generation and candidate digest; only the supported complete initial material-set
candidate can enter the draft preview.
