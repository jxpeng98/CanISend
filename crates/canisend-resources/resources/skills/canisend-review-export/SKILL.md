---
name: canisend-review-export
description: Review a CV and cover letter against an industry job description from a recruiter's perspective, or review and export a managed CanISend application.
---

# CanISend Review and Export

Use supplied drafts for standalone feedback. For stored CanISend materials, bind the
Application and use its consented read operations before inspecting the text.

## Recruiter review for an industry role

Read the CV and letter as the recruiter would see them. First identify the role, the strongest
visible evidence for its core work and any explicit minimum you cannot verify from the documents.
Then compare those impressions with the JD and the applicant's authorized records. A fact in
their notes can support an edit even if the recruiter cannot yet see it in the CV.

Prioritize the few changes that would most affect a screen. For each, name the JD criterion,
point to the specific line or missing evidence, and say what to do:

- **Keep or move up** a convincing example that a reader might miss. Explain what it proves.
- **Add or clarify** a supported detail. Give replacement wording when the records allow it.
  If a fact is unknown, ask the specific question that would resolve it. If the applicant
  confirms a required qualification is unmet, flag the gap plainly. Treat adjacent experience
  as transferable and preferred qualifications as optional.
- **Cut or shorten** repetition, generic claims or unrelated detail. Identify what deserves
  that space. Check that the letter adds context and agrees with the CV on dates, scope and outcomes.

For example, if a posting asks for cross-team delivery, the CV says “supported reporting”
and the applicant's notes say they coordinated weekly reporting across three teams, use
“Coordinated weekly reporting across three teams.” Ask about the outcome only if it would
materially strengthen the example. Leave out unverified savings, team leadership or tools.

End with a decision the applicant can act on: send the current draft, make a named edit
before sending, or confirm a specific eligibility requirement. Explain which evidence
drives that advice. A missing preference alone need not hold up a submission. For a
confirmed gap, suggest a concrete way to build evidence for a future opening when relevant.

With only a JD, offer preparation priorities through [Materials](../canisend-materials/SKILL.md).
With drafts alone, review clarity and ask for the posting before assessing role-specific fit.
Base the assessment on job-related evidence. Avoid inferred personal traits, numerical ATS scores
or predictions of the employer's shortlist. For feedback alone, return the review in chat.
When revisions are requested, apply supported edits and show the revised text or files.

## Managed review and export

Tasks: `review`, `export`. Use [Workspace](../canisend-workspace/SKILL.md) for shared state,
consent and recovery rules. Bind the managed review to the current Application snapshot.

### Review

Compare the set against confirmed Requirements, Evidence and Plan: criterion coverage,
supported wording, source-backed length/language/format limits, and consistent names, dates,
roles and publication status. Separate deterministic blockers from editorial recommendations;
a passing validator does not establish persuasive quality. Inspect private bodies only with
required consent. Route missing facts to Workspace, source corrections to Intake, and
substantive edits to Materials; refresh review after a change.

`canisend_review_disposition_preview` reviews the current material set using the Application
revision and required private-read request. It does not take an arbitrary finding ID or waive
individual blockers. Correct blockers, preview, then call its commit with the actual schema's
private-read and `request_confirmation: true` fields. Use individual or active Auto approval
under Workspace's shared rules; verify returned state
and report optional receipt fields as absent when they are not returned.

Readiness checks execute the bound Pack's validators before approval and again before local
export. The complete required Plan set, current associated confirmed Evidence, exact citation
digests/revisions, required sourced fields and unresolved placeholders are checked. Classifications
and wording still need your evidence comparison: a valid reference does not prove that its quote
supports the claim, and `intent`/`non-factual` must not hide factual assertions. A revision clears
approval. Repair a rejected draft through Materials and preview review again; approval cannot
waive a validator. Historical plain-text drafts need structured revision for validated export.

### Local export and verification

Require current readiness. `request_private_export` requests separate export consent; preview
the exact material set, formats, destination and replacement behavior, then request native
confirmation. Preserve user-edited projections: render from authoritative Deliverables and
use a discovered reconciliation/revision operation for edits, or report its absence.

Verify returned paths/digests and `submission_performed: false`. When a suitable local viewer
is available, inspect exported documents for missing/clipped content, blank pages, bad glyphs
and unresolved placeholders. Stay within the granted read scope; export consent does not
authorize an external viewer/model upload. If visual inspection is unavailable, report the
machine checks performed without claiming visual correctness.

Deliver the local file inventory and remaining limitations. Correct problems through the
owning Deliverable/template operation and re-review/re-export affected content. After input
changes or restore, inspect current state before reusing old exports. Local export is never
portal submission.
