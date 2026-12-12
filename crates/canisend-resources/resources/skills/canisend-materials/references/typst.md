<!-- canisend:typst-preview:start -->
## Typst Preview templates

For standalone documents, run `typst --version` first. Both packages require Typst 0.15.0 or later.
If the CLI is missing or too old, deliver the editable source and report the required version.
Switching package namespaces cannot fix a compiler mismatch. For managed Deliverables,
CanISend supplies its own offline compiler.

Keep the full version in each import. Change it only during a reviewed upgrade.

| Material | Package import | Local fallback | Entry point |
| --- | --- | --- | --- |
| CV or industry résumé | `@preview/modernpro-cv:2.2.0` | `@local/modernpro-cv:2.2.0` | `cv` |
| Cover letter | `@preview/modernpro-coverletter:1.1.0` | `@local/modernpro-coverletter:1.1.0` | `coverletter` |
| Research or teaching statement | `@preview/modernpro-coverletter:1.1.0` | `@local/modernpro-coverletter:1.1.0` | `statement` |

Define the same reviewed `profile` values inline in each document. These fictional values are
syntax examples, not applicant facts; replace them with user-reviewed information:

```typst
#let profile = (
  name: [Fictional Candidate],
  contacts: ((text: [candidate\@example.invalid], link: "mailto:candidate@example.invalid"),),
)
```

Use the relevant snippet after the profile definition. Prefer a single column for a CV.
ModernPro CV 2.2.0 keeps each bullet inside an entry together. A long nested list can extend
past the page even when compilation succeeds. The helper below keeps the heading with the
first detail and lets the list flow across pages. For an existing long entry, add the helper
after the import and change `#entry(` to `#flowing-entry(`, keeping the same arguments.

```typst
#import "@preview/modernpro-cv:2.2.0": cv, section, entry
#let flowing-entry(details: none, description: none, ..fields) = {
  block(sticky: true, below: 0pt, entry(..fields))
  if details in (none, [], "") { description } else { details }
}
#show: cv.with(profile: profile, theme: (font: "Libertinus Serif"), options: (last-updated: false))
#section("Experience")
#flowing-entry(
  title: [Research Assistant], right: [2023–2025], meta: [Example Lab],
  details: [
    - Prepared survey data for analysis
      - Cleaned survey records.
      - Documented the team's data dictionary.
  ],
)
```

For a cover letter, supply reviewed recipient values and write short paragraphs:

```typst
#import "@preview/modernpro-coverletter:1.1.0": coverletter
#show: coverletter.with(
  profile: profile,
  recipient: (organization: [Example Organization], greeting: [Dear Hiring Team,]),
  theme: (font: "Libertinus Serif"),
)
Replace with reviewed letter text.
```

Use the same package for each statement; set its title and headings to the actual requirements:

```typst
#import "@preview/modernpro-coverletter:1.1.0": statement
#show: statement.with(profile: profile, title: [Research Statement], theme: (font: "Libertinus Serif"))
= Research agenda
Replace with reviewed statement text.
```

Compile with `typst compile cv.typ cv.pdf` or the corresponding letter or statement paths.
Escape Typst syntax in user text, including `\@` in content blocks. Omit optional icons
and photos unless requested. If the compiler reports a syntax or font problem, fix it
in the source or environment. Check the PDF visually and
compare its extracted text (`pdftotext -layout cv.pdf -`) with the draft. Verify the contacts,
page breaks, number of items and last item in each long list before delivery.

### Offline fallback for standalone files

Cached `@preview` packages work offline. Only if the exact package cannot be downloaded or
found in the cache, check for an already installed local package. CanISend does not install
these packages. Run `typst info` and open `local/<name>/<version>/` under its package path.

1. Check the package name, version, compiler requirement and entry point in `typst.toml`.
   Verify the entry file with `shasum -a 256 FILE` on macOS, `sha256sum FILE` on Linux or
   `Get-FileHash FILE -Algorithm SHA256` on Windows. Compare the digest with the table below.
2. If the package is absent or any check fails, stop and report the missing or mismatched
   item. Preserve the source. Never substitute a different version or copy a template file.
3. In a temporary copy of the draft, change only `@preview` to `@local` and compile again.
   Preserve the portable `@preview` import in the editable original and disclose the fallback.

| Entry file | SHA-256 |
| --- | --- |
| `modernpro-cv.typ` | `5e9473021a5efe12a034be25a7c8ec64ca2bbd16b6f3a502d8c77b61c9e0d9a0` |
| `modernpro-coverletter.typ` | `494eb17ece6c7a48e5c99dc70a35c944cee4183aba59fc676ba65a484100ea66` |

### Managed Deliverables and upgrades

CanISend-managed Deliverables use the verified template in their exact bound Workflow Pack,
through structured content, review and guarded export. The embedded renderer works offline and
does not compile arbitrary Preview imports or user-authored Typst. A standalone PDF is not a
CanISend-reviewed export. Do not replace managed projections with these examples or treat template
placeholders as Evidence. Existing Applications retain their original Pack/template identity.

After upgrading the CLI, run `canisend --workspace PATH workspace upgrade` to refresh project
Skills, including this template guidance; global Skills use `host setup --host HOST --scope global`.
Reconnect the Host and reread the installed Materials Skill for current pins and APIs. Bundled
Host guides delegate authoring details to this Skill; a durable pointer in user-owned `AGENTS.md`
does not need new version numbers on each template upgrade. Exported Agent packs still contain
resource snapshots; use the selected Workspace/Host's managed Skills for ongoing work, and
regenerate a pack when its protocol or workflow instructions change. Never overwrite a user's
`AGENTS.md` or `CLAUDE.md`.

API references: [CV](https://typst.app/universe/package/modernpro-cv/),
[letters and statements](https://typst.app/universe/package/modernpro-coverletter/),
[package versions and caching](https://github.com/typst/packages/blob/main/README.md).
<!-- canisend:typst-preview:end -->
