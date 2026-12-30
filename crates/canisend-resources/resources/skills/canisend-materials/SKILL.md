---
name: canisend-materials
description: Tailor an industry résumé and cover letter to a job description, draft standalone CVs or statements, and plan or revise CanISend application materials.
---

# CanISend Materials

## Standalone materials

When the user asks for a CV, start with the material they supplied or authorized you to read.
Draft in their requested language and format. Preserve the dates, titles and attribution they provide, and
select and order entries for their intended audience. Omit uncertain details and flag any
gap that would materially change the draft. If there is too little to draft, ask one focused
question about their most relevant experience. Resume an existing draft in place, preserving edits.

For a standalone file, use the Host's file tools in the user's chosen directory or an ordinary
user-owned workspace directory such as `inputs/cv/`. Deliver the editable draft. For a PDF,
use the [Typst examples](references/typst.md), compile locally, inspect the result and return
the source and PDF paths. If compilation fails, deliver the source and identify the failed check.
No opportunity, Profile import, MCP connection or Application is needed for standalone authoring.

## Tailor an industry application

Read the job description (JD) for the work the person will do, the level of responsibility,
explicit minimum qualifications, preferences and requested files. With only a JD, give the
applicant a short preparation brief: which examples to gather first, what each would demonstrate,
and which submission instructions matter. Once they supply records, match the most consequential
criteria to concrete examples. A preference can help decide between two examples; keep an explicit
minimum visible even when the applicant lacks evidence for it.

- **CV or résumé.** Put the strongest relevant experience or project near the top. Within each
  role, lead with a bullet showing what the applicant did, for whom, and the result they can
  support. Use the employer's terminology where the work is equivalent. Preserve official titles,
  dates and individual contributions. When moving from academia, translate a method, deliverable
  or collaboration into terms the hiring team will recognize. Keep publications, teaching or
  technical depth when they demonstrate a criterion. Condense unrelated entries. Use clear
  headings, readable text and the requested format and length.
- **Cover letter.** When requested by the user or posting, open with the specific role and the
  employer's stated need. Develop one relevant example: the problem, the applicant's decision
  or action, and what changed. Connect it to the work ahead. Use a genuine reason for interest
  when supplied; a concrete connection to the role is sufficient. A letter can explain a career
  transition or the judgment behind a résumé bullet. Skip repeated chronology and generic praise.
  If the posting excludes letters, keep any user-requested practice draft outside the submission set.

For example, a lab coordinator who reconciled conflicting bookings and sent a weekly schedule
can use that detail for an operations role. Claiming a reduction in delays would require a
record of that outcome. Use the [recruiter review](../canisend-review-export/SKILL.md) to
check the resulting documents against the posting. For a managed Generic Pack application,
the résumé can be the `primary-document` and a requested letter a `supporting-document`.
Use the bound catalog, posting and confirmed Plan to determine the actual set.

## Application materials

Tasks: `fit-plan`, `drafting`. When the user requests a managed Deliverable, use
[Workspace](../canisend-workspace/SKILL.md) for the exact Application binding and consent.

### Fit and Plan

Read the verified Pack catalog, including every kind's minimum/maximum count, plus confirmed
Requirements and Evidence. Explain direct, partial, missing or ambiguous support without
inventing a score or probability. Identify the fact/change needed to resolve each gap and
claims the Evidence cannot support. Persist only schema-supported values.

Associate selected Evidence separately and refresh context before proposing the Plan.
Reuse the user's proceed/hold decision, asking only if missing. Use
`canisend_plan_propose_preview`/commit, then `canisend_plan_confirm_preview`/commit with
their authorization requests under Workspace's shared rules, including active Auto approval.
A saved proposal is not confirmation; hold forbids drafting.

Specify purpose, audience, outline, source-backed constraints and Requirement coverage for the
complete material set. Derive kinds/headings from the Pack and opportunity, not an assumed
academic workflow. Keep documents complementary and facts consistent; distinguish completed
work, team contributions and future intentions. Do not strengthen a claim beyond its Evidence.

### Draft and revise

- Ground factual claims in confirmed, associated Evidence. Mark missing support explicitly;
  unresolved placeholders are not final-ready content.
- Initial `canisend_deliverable_draft_preview` takes the **complete** Plan/Pack material set,
  not one appended document. Include cover letter and CV together when both are required.
  Draft fields are `kind`, `title`, `media_type`, `content`; do not invent IDs or legacy claim
  fields. Check candidate support yourself: `canisend_deliverable_audit` reads stored drafts.
- For ready-to-review content use `media_type: application/vnd.canisend.deliverable+json`.
  `content` is a JSON string matching resource `schema.v3.deliverable-document`:
  `format: canisend.deliverable-document/v3`, ordered `fields` and `sections`, and
  `unresolved_fields`. Each field has `key` and `value`; each section has `id`, `heading`
  (string or null) and `body`. Each value/body has `text`, `role`, `evidence`, `requirements`.
  Text is literal; put section headings in `heading`, not Markdown markers in `text`.
  Roles are `evidence-bound` (exact associated Evidence ID/revision/SHA-256 citations),
  `requirement-bound` (confirmed Requirement ID/revision citations), `intent`, or `non-factual`.
  Intent and non-factual text have empty citation arrays. Never relabel a factual assertion
  to avoid a missing citation. Use the actual discovered references, not invented values.
  Read `required_evidence_fields` from the bound Pack's `placeholder-free` validator.
  Include each listed key as an `evidence-bound` field, for example `candidate-name` and
  `email` when required by the academic Pack. Use one supported name. Conflicting
  `candidate-name`, `applicant-name` and `name` values block approval and export.
  Include reviewed contact and recipient fields
  supported by the bound template. Do not infer identity from a title or import unrelated
  Profile fields automatically.
- Legacy `text/plain` and `text/markdown` remain readable/editable drafts; Markdown is literal.
  Packs with readiness validators require structured revision before approval/export.
  An unresolved field or `[TODO`, `[TBD`, `[PLACEHOLDER` marker blocks final readiness.
- For a Submitted local task, `canisend_local_task_draft_preview` binds its exact generation
  and candidate digest, with private-read consent. The same complete-set rule applies.
- Use `canisend_deliverable_draft_commit` for the initial set. Once materials exist, use
  `canisend_deliverable_revise_preview`/commit for the existing UUID. Follow each current
  schema and applicable user authorization; then audit the stored result with the required read consent.

### Recover corrected inputs

Proposed Requirements go to [Intake](../canisend-intake/SKILL.md) for decisions first.
Reassess fit, then rebuild a `stale` Plan through the existing proposal route, preserving
identity. Confirm the new Plan; preserve existing material kinds/counts because changing the
material set is not supported by this recovery route. Report that gap if it is requested.

Revise each affected material using its existing UUID and current Application revision.
Reassess old content with the required read consent, retain supported/accepted content outside
the change, and route new facts through Evidence confirmation. Materials stay stale until
updated and reviewed again; old exports remain historical. Hand current references and
remaining gaps to [Review/export](../canisend-review-export/SKILL.md).

Check the bound template when a correction must appear in the PDF. The academic ModernPro
cover letter renders section bodies without their headings. Put required wording in the
reviewed paragraphs and verify it in the output within the granted read scope.
