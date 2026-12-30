# Dependency assurance

CanISend checks dependency advisories, licenses, duplicate/banned packages, and sources whenever a
Cargo manifest, lockfile, `deny.toml`, its exception authority, the validator, or the guarded
renderer/template boundary changes. The dedicated `dependency-assurance` workflow is read-only
development evidence. Candidate source qualification reruns `cargo deny`; neither result replaces
exact packaged-binary qualification.

## Local checks

Run both checks after a dependency or policy change:

```console
cargo run -p xtask --locked -- dependencies check
cargo deny check advisories bans licenses sources
```

The first command verifies that
[`release/dependency-advisory-exceptions.json`](../../release/dependency-advisory-exceptions.json)
matches every `deny.toml` exception and the current third-party portion of `Cargo.lock`. Workspace
package version-only transitions do not change that fingerprint. Adding, removing, or changing a
third-party package does, which forces a fresh review.

Every exception records:

- its exact RustSec ID and classification;
- a named owner and product-specific reachability statement identical to `deny.toml`;
- `reviewed_on`, `review_by`, and `expires_on` dates;
- a concrete removal condition; and
- an HTTPS upstream issue, commit, or advisory-tracking reference.

Reviews are valid for at most 14 days and exceptions for at most 30 days. The current lock-bound
set was re-reviewed on 2026-09-19 after a fresh advisory scan found `RUSTSEC-2026-0285` in
`rustls 0.23.42`. The compatible lock update moves rustls to 0.23.45, its crypto and WebPKI
dependencies to patched versions, and the yanked `chacha20 0.10.1` to 0.10.2. The graph still has
751 third-party packages, and no renderer, font, bibliography, GTK or pattern input changed. That
`cargo-deny 0.19.7` advisory, ban, license and source check passed.

The same 23 exceptions were re-reviewed on 2026-10-04 after CI rejected the overdue 2026-10-03
review. A fresh `cargo-deny 0.19.7` scan against RustSec database commit
`ef6173cbc5c50ec8166f9a5b28f07834144373ee` passed advisories, bans, licenses and sources;
existing duplicate and unmatched-license warnings remain. The lock fingerprint remains
`90de0659277c7aa1f940e059931b95403502e44800218c6e72038c2243135ea9` for 751 third-party
packages. The structured projection and updated templates still pass text as literals, use
embedded fonts and leave the bibliography helper declaration-only. The reverse dependency
review also checked `lopdf 0.42.0`: its `ttf-parser` call is in `FontData::new`, an unused PDF
creation API, not CanISend's PDF load/text-extraction path. GTK and pattern input boundaries
remain unchanged. No exception was added and no input or platform scope was expanded.

On 2026-12-01 the testing release updated SQLite, its Rust binding, rmcp, Rustls,
WebPKI, Tokio, URL and cookie. Against RustSec database
`de4a3c7e9234de943aab02d2def9a317873c6dc4`, cargo-deny 0.19.5 reported 12 fewer
vulnerability diagnostics after the update. The 23 existing exceptions were rechecked
against the new lock fingerprint. The fixed renderer, embedded fonts, bibliography helper
and desktop capability inputs retain their reviewed boundaries. The maintainer approved two additional
time-limited maintenance exceptions for this testing release. The CLI still uses chrono
through its dependencies, including for feed timestamps. The managed renderer links
unsafe-libyaml through Typst and Hayagriva and accepts structured document data. The
machine record lists the upstream trackers and removal conditions for both entries.

On 2026-12-12, `cargo tree --locked --offline` confirmed that the Beta.15 workspace and fuzz
graphs both resolve `serde_json 1.0.157`. The workspace now requires at least that patch.
`canisend-io` uses the already locked `typst-layout` and `typst-library` 0.15.1 directly to check
rendered glyphs. The 760-package third-party fingerprint is unchanged. With the existing 25
exceptions, cargo-deny 0.19.7 passed all four checks against RustSec revision
`9af89d8dc6de67777f9d58b78106c8add835ea2b`. Warnings covered 50 duplicate-version groups,
10 unmatched advisory exceptions, two unused license allowances and the yanked
`pin-project-lite 0.2.17` inherited from Beta.14. This check did not renew any exception.

### Beta.15 follow-up on 2026-12-12

Both lockfiles now use `pin-project-lite 0.2.19`. No other package version changed.
The 760-package workspace fingerprint is
`40940311fe5b70f132f15a93944ef06d0c6dafae21affb6c56073baaa8c8370a`.
RustSec [withdrew the GTK3 advisories](https://github.com/RustSec/advisory-db/commit/b266fb89baa88c73c6aaa53e0e87509c80bdf962).
The ten corresponding ignores, RUSTSEC-2024-0411 through RUSTSEC-2024-0420, were removed
from both policy files. Each of the remaining 15 IDs matched the new graph.

The six-target check covers every native target and the additional Linux ARM64 registry build.
`cargo-deny 0.19.7 --workspace --locked --all-features` checked advisories, bans, licenses
and sources against RustSec revision `9af89d8dc6de67777f9d58b78106c8add835ea2b`.
It reported zero errors, no advisory warnings, 50 duplicate-version warnings and two
unused license allowances. A separate Linux ARM64 scan also passed.

| Reviewed scope | Exceptions at review | Boundary |
| --- | ---: | --- |
| CLI rendering and bundled assets | 8 | Two quick-xml advisories, two font libraries, bincode, paste and two YAML libraries. The new Han font is embedded and hash-checked. |
| CLI time handling | 1 | chrono is used by feed-rs, rmcp and Typst. Feed timestamps can come from outside the application. |
| Desktop only | 6 | Five rust-unic libraries support checked-in URL patterns. proc-macro-error runs at compile time on the Linux GUI path. |

The review deadline was 2026-12-15. All 15 exceptions expired on 2026-12-16.
The graph review above did not extend owner authorization. Check the
[machine record](../../release/dependency-advisory-exceptions.json) for subsequent decisions.

### Beta.15 registry review on 2026-12-30

The initial six-target scan failed on RUSTSEC-2026-0736 in the HTML import path.
Both lockfiles now select html2text 0.17.5 and the workspace requires that patch.
The desktop graph also replaces yanked field-offset 0.3.6 with 0.3.8. The resulting
767-package fingerprint is
`0915a81b9e412c77712a87f8e12e8a33d216b502cb835bd99e9caed8292a280a`.
With RustSec revision `55fbfd28e673c42dbf029e5ad0271f8b8c68d22f`, cargo-deny
0.19.7 passed advisories, bans, licenses and sources. The remaining warnings were
57 duplicate-version groups and two unused license allowances.

Reverse trees confirmed all 15 existing exceptions. The six desktop entries are
absent from the CLI graph. Typst retains the two YAML libraries, syntax assets,
paste, font dependencies and citationberg via Hayagriva. The fixed projector
still quotes text, embeds fonts and exposes no bibliography inputs. Feed timestamps
still reach chrono. The affected quick-xml path remains restricted as described
below. No new exception was added. The review is due 2027-01-13 and the exceptions
expire 2027-01-14. Reassess immediately if input boundaries change.

## Vulnerability boundary

`RUSTSEC-2026-0194` and `RUSTSEC-2026-0195` concern `quick-xml 0.38.4`, which remains in Typst's
bibliography dependency chain even though another root dependency already uses patched
`quick-xml 0.41.0`. CanISend's renderer accepts structured, bounded document data and uses fixed
Typst projections; it accepts no bibliography, CSL, or XML render input and never invokes the
embedded template's declaration-only bibliography helper.

`dependencies check` enforces that boundary in source. Adding a bibliography/helper invocation,
changing the helper from declaration-only, or exposing the affected parser fails the source gate.
The permanent removal condition is to move the Typst citation chain to `quick-xml 0.41` or later.
Until then, either exception expiring or its input becoming reachable blocks the Alpha candidate.

The remaining Linux GUI macro dependency is absent from the published CLI.
The rust-unic path receives only checked-in Tauri patterns,
and the font/parser paths receive only embedded release-verified assets. Expanding those inputs or
public platforms invalidates the relevant exception immediately.
