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

The next exception review is due 2026-12-15, with hard expiry on 2026-12-16.
The machine record binds each entry to the current dependency graph.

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

Unmaintained GTK3 crates remain compile-graph-only for Tauri's nonpublished Linux GUI backend;
Linux public artifacts are CLI-only. The rust-unic path receives only checked-in Tauri patterns,
and the font/parser paths receive only embedded release-verified assets. Expanding those inputs or
public platforms invalidates the relevant exception immediately.
