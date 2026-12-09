<!-- canisend:typst-preview:start -->
## Typst Preview templates

For user-owned standalone Typst files, import these exact packages. No template repository
checkout or copied package implementation is needed. Keep the full version in every import;
change it only during a reviewed upgrade, then compile and inspect the affected PDFs.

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

Use one of the following snippets in each file, after its profile definition. For a CV, prefer
one column with a clear PDF reading order:

```typst
#import "@preview/modernpro-cv:2.2.0": cv, section, entry
#show: cv.with(profile: profile, theme: (font: "Libertinus Serif"), options: (last-updated: false))
#section("Experience")
#entry(
  title: [Research Assistant], right: [2023–2025], meta: [Example Lab],
  details: [Cleaned survey records and documented the team's data dictionary.],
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

Compile a user-owned file with `typst compile cv.typ cv.pdf` (or the corresponding letter or
statement paths) in the external Typst CLI. Its first import of a version requires a package
download; cached packages work offline. If Typst cannot obtain that exact `@preview` version,
because it is not yet published on Typst Universe or the computer is offline without a cached
copy, use the local fallback: change only `@preview` to `@local`, keeping the package name and
version. Typst reads it from `{data-dir}/typst/packages/local/<name>/<version>/`, where
`{data-dir}` is `~/Library/Application Support` on macOS, `$XDG_DATA_HOME` or `~/.local/share`
on Linux and `%APPDATA%` on Windows. If neither import resolves, stop and report the compiler
error; never substitute another version or copy a template file. Ensure the selected font is
available to that compiler.
Escape Typst syntax in user text, including `\@` in content blocks; omit optional icons and
photos unless requested. Inspect contacts, page breaks and extracted PDF text before delivery.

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
