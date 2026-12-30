# CanISend 1.0 release policy

## Current state

- Checked-in source: `1.0.0-beta.15`.
- [Beta.15](#beta15-registry-publication) is available on npm `next` and PyPI for
  macOS ARM64 and Linux GNU x86_64/arm64.
- Cargo provides [Beta.15](https://crates.io/crates/canisend/1.0.0-beta.15) and all seven dependency crates.
- Latest public checkpoint: [`v1.0.0-beta.1`](https://github.com/jxpeng98/CanISend/releases/tag/v1.0.0-beta.1),
  built once from `6e1397b79031cad54e794ccdc9edca2153f23b3e`, independently reverified, and
  recorded as qualified against candidate run `33281162734`.
- Local package-channel candidates: deterministic Homebrew, Scoop, and WinGet review files derived
  from the exact qualified public archives, with publication explicitly unauthorized.
- Release-path ordering after qualified Beta.1: feature freeze is active, the private Beta.2
  source is prepared, and one nonpublishing native candidate has passed independent verification
  at protected source `2ae2b507b953eef3101aa9689bd60f91a0046605`. Beta.2 remains untagged,
  unpublished, and unqualified; the exact identities are retained in the
  [private candidate note](docs/notes/rust-native/2026-09-04-beta2-private-candidate.md). The
  consented body-free invited cohort is the next evidence gate before RC.1. The active step is
  derived from the qualification ledger and the
  [1.0 Roadmap](docs/superpowers/plans/2026-07-25-1.0-release-roadmap.md). The ledger retains the
  qualified Beta.1 artifact source `6e1397b79031cad54e794ccdc9edca2153f23b3e`.
- License for current CanISend-authored source and future releases: `GPL-3.0-only`. Historical tags
  retain their original license facts.
- Machine stage: Beta / `beta-qualifying`; feature-freeze status is independently recorded in
  `release/qualification-ledger.json`. RC and Stable remain unauthorized until their gates pass.

The owner authorized local npm testing prereleases on `next`, with the supported platforms listed
in the npm package itself. Starting with `1.0.0-beta.4`, publish one self-contained `canisend`
package with executables under `native/`; no platform package or installation-time download is
needed. Build, install and validate those exact bytes through the main-only npm path in
`release.yml`, using OIDC. This registry-only scope does not qualify a complete Beta
checkpoint or refresh real-Host evidence. Cargo publication remains separate.

Published single npm package: `canisend@1.0.0-beta.6`, from source
`e9ba8ea7364dbad152482db7ba99a45a0273007d`, verified in
[CI run 34533668709](https://github.com/jxpeng98/CanISend/actions/runs/34533668709).
The published tarball SHA-256 is
`35093c1ef29cd9642f905f0a1c5abcaa20d6dcea9f6314e2fb1abe5677350ba8`.
OIDC publication, provenance, registry digests, native/source byte comparison and fresh
Workspace installation passed. The supported npm platform remains macOS ARM64; `latest`
still points to Beta.3. Beta.6 includes shorter Agent instructions and Skills, scoped optional
Auto approval and readable, combined confirmation forms. The five Skill entrypoints, Agent
protocol and Workspace format are unchanged. Independent registry signature/attestation,
exact CI-package comparison and fresh installation checks passed.

Required integration CI passed in [PR #231](https://github.com/jxpeng98/CanISend/pull/231).
The dependency authority was re-reviewed on 2026-09-19 after upgrading the reachable rustls
vulnerability to 0.23.45 and the yanked chacha20 release to 0.10.2. This does not claim full
native or Host qualification.

The prior Beta.5 remains immutable at source `a2f8b06a75f3fcee8c6aaf638ac3e2310c6ae423`,
published in [CI run 34285066117](https://github.com/jxpeng98/CanISend/actions/runs/34285066117),
with tarball SHA-256 `d54047c553366fe0d7b5c0c67ac1f937f4ec7c06036e7cb04b1ca139af48aed7`.

The prior single-package Beta.4 remains immutable at source
`2886c3c6a652aefedf07b2a011141777d66fec57`.

Historical npm packages: `canisend@1.0.0-beta.3` and `canisend-darwin-arm64@1.0.0-beta.3`, from
source `9774d125fdbd55583475103171de0cdbb6488571`. The `next` install was independently downloaded
and verified against the exact published tarball, native executable and included source archive.
Registry readback also reports `latest` pointing to this first version. The version's supported
npm platform is macOS ARM64. Future CI should publish a new version rather than attempt to
overwrite these immutable registry packages.

The owner separately authorized Cargo and PyPI testing publication. Cargo's `canisend`
and seven dependency crates are published at `1.0.0-beta.6`, from
`d59984438c1a34e12743398b0d0ad0a5a953836d`. All eight downloaded registry archives match
the verified candidates. A clean `cargo install --locked`, doctor, fresh Workspace and all
nine MCP protocol tests passed. Registry builds report `git_revision: unknown`; their
`.cargo_vcs_info.json` and archive checksums retain the source identity. Local exact-package
evidence is in `dist/cargo-beta6-publication/verification.json`.

PyPI's native macOS ARM64 wheel uses version `1.0.0b6`, from
`1f56a6d81605cf53655a2843f974cafbf79d61b2`, tracked by
[release run 34541765388](https://github.com/jxpeng98/CanISend/actions/runs/34541765388).
The independent `pypi_only` path checks the wheel and installed MCP, publishes through the
existing `pypi` environment using OIDC, and verifies exact registry bytes and a fresh
installation. The first attempt stopped before upload because its smoke script required
`rg`; PR #234 replaced that dependency with the system `grep`. TestPyPI remains unused.
These channels do not qualify a full native checkpoint or renew dependency exceptions.

Beta.7 adds `workspace upgrade` to refresh existing project Skills using the installed
CLI, restore missing managed files and preserve user edits. `--host` selects or installs
one Host. Workspace v4 compatibility checks and existing migrations are reused; no legacy
Workspace import or new schema is introduced. The owner requested publication without
tracking its outcome, so Beta.7 has no verified-publication claim here. The Beta.6 records
above retain the last independently verified registry artifacts.

Beta.8 packages the CLI clarity work merged in [PR #237](https://github.com/jxpeng98/CanISend/pull/237):
all 40 commands have simpler help, common output options and shortcuts; metadata lists and
consented private reads produce more useful text. Canonical commands and JSON contracts remain
compatible. Publication is authorized for npm `next`, Cargo and PyPI, without following outcomes.
This preparation adds no verified-publication claim and preserves the historical records above.

Beta.9 adds guided Codex permission planning without granting product consent or writing global
Host approvals. It also carries the refreshed dependency review and patched rustls lock. The
registry-only npm, Cargo and PyPI testing route remains separate from full native qualification;
real-Host dogfood, local macOS release-evidence ingestion and a complete five-target matrix are
still required before Beta.9 can become a qualified GitHub checkpoint.
The owner authorized GitHub-hosted registry-only builds through npm and PyPI Trusted Publishers
and a repository-scoped Cargo registry token. Those jobs verify exact registry bytes and clean
installs, but do not satisfy or replace the local macOS and full native qualification gates.

Registry publication completed from source `7581d2f72e4d753e1c220d68e05d5e55ea310fa0`
in [run 35473707357](https://github.com/jxpeng98/CanISend/actions/runs/35473707357):

- npm published `canisend@1.0.0-beta.9` with OIDC provenance and moved `next` to Beta.9;
  `latest` remains Beta.3. The exact retained candidate matches the public tarball, whose SHA-256
  is `acf987588d9071ba33fbbd15ec7cc1e99ae7964bb1b682c29df97db4ae6e363a`.
- Cargo published `canisend` and all seven dependency crates at `1.0.0-beta.9`. All eight public
  archives match source candidates and crates.io checksums; a locked clean install, fresh
  Workspace and all nine MCP protocol tests passed. The idempotent readback also passed in
  [run 35475205555](https://github.com/jxpeng98/CanISend/actions/runs/35475205555)
  without attempting another upload.
- PyPI published the macOS ARM64 wheel as `canisend==1.0.0b9` through its `pypi` OIDC
  environment. CI matched the public wheel to the retained candidate and passed a fresh install;
  its SHA-256 is `65a1a4f54601a4068630130b74fc11085bcf1d39d81e806bdf67f0f500fd6db4`.

The first run concluded red only because Cargo dry-run removes temporary package archives and npm
initially returned its documented processing response. [PR #241](https://github.com/jxpeng98/CanISend/pull/241)
preserves future Cargo candidates, verifies registry checksums, retries npm readback and fails
closed on partial or unexpected registry state. The exact local machine record is
`dist/beta9-registry-publication/verification.json`. No Git tag or GitHub Release was created.

Beta.10 extends the registry-only build path to native Linux GNU x86_64 and arm64 runners.
The npm candidate carries both Linux binaries with the existing macOS arm64 binary, and PyPI
builds one wheel per platform. Registry publication completed from source
`ed0ce00a82c5190e4764f636f5a0d65c71f22976` in
[run 35704356744](https://github.com/jxpeng98/CanISend/actions/runs/35704356744):

- npm published `canisend@1.0.0-beta.10`, moved `next` to Beta.10 and retained `latest` at
  Beta.3. Its three native targets passed exact-byte and clean-install checks; the public tarball
  SHA-256 is `ad9d3a0a597fa462dd1309cfccf2761d4014ca27d9da781cbf33b89d2867c8e7`.
- Cargo published `canisend` and all seven dependency crates at `1.0.0-beta.10`. All eight
  registry archives matched their candidates and checksums; locked installation, Workspace and
  MCP checks passed. The public `canisend` crate checksum is
  `5a714987f5f567230e50c49e31344495a600a2892a25d3fd7ad1cfd9eb6ed051`.
- PyPI published three `canisend==1.0.0b10` wheels. Their SHA-256 values are
  `47d6047c0d1d5daef5c1f87a7dba8f064793e576731b87235243a84753437ad3` for macOS arm64,
  `4b828d36fdd178a7378d04230a6970336b49613632d2d6b3bb107ddd77e55f9c` for Linux x86_64,
  and `e4a64a4968021b1fb1ed2394771e57b86ac8cc6ce563e407341150f5af5039cf` for Linux arm64.
  All three passed exact-byte and fresh-install checks.

The first PyPI arm64 readback ran before that runner's index view had converged. A same-source
rerun passed, and [PR #244](https://github.com/jxpeng98/CanISend/pull/244) adds bounded readback
retry for later releases. Each Linux candidate passed native installation before upload and
registry installation after upload. This does not add a sixth qualified GitHub Release target,
create a Git tag or GitHub Release, or claim full Beta/Host qualification.

Beta.11 carries the evidence-bound academic packages, resumable Profile interviews and Typst
updates merged in [PR #246](https://github.com/jxpeng98/CanISend/pull/246). Version preparation
passed protected CI in [PR #247](https://github.com/jxpeng98/CanISend/pull/247). Registry
publication completed from source `64c3bbd5f74c2ee2f436b764a427cf676841d136` in
[run 37333356088](https://github.com/jxpeng98/CanISend/actions/runs/37333356088):

- npm published `canisend@1.0.0-beta.11` with OIDC provenance, moved `next` to Beta.11,
  and retained `latest` at Beta.3. Its three native targets passed exact-byte and clean-install
  checks. The public tarball SHA-256 is `e7d4808990710488f04f992e975b7b97fff9f43ac0e65b5f4edb342a7446f41c`.
- Cargo published `canisend` and all seven dependency crates at `1.0.0-beta.11`.
  All eight public archives match the source candidates and registry checksums; locked clean
  installation, Workspace checks and nine MCP protocol tests passed. Independent readback binds
  every archive to the exact source above. The public `canisend` checksum is
  `b4154928895941cc6767df06d908a43b053acff0bd82ca08a752af937c6b0f60`.
- PyPI published three `canisend==1.0.0b11` wheels. All three public files match the exact CI
  candidates and checksums; fresh installation passed on each platform.

| PyPI wheel | SHA-256 |
| --- | --- |
| `canisend-1.0.0b11-py3-none-macosx_11_0_arm64.whl` | `ba26e89784d522c55c96530986c9554bdf484527d99e118a1ab3ddcb3c2b5d04` |
| `canisend-1.0.0b11-py3-none-manylinux_2_35_aarch64.whl` | `70406298570ddaf38de86f5a001624cbc74a3383e9c976aa7fadf5e2a66f1f22` |
| `canisend-1.0.0b11-py3-none-manylinux_2_35_x86_64.whl` | `a0d55327b287cbbdd8dd9d06c9f22bd0fcaa843136f5e260a4b226aa4e513232` |

Independent Linux ARM64 installation also passed for the exact npm package and PyPI wheel,
including Workspace and Agent v4 MCP checks. npm registry signature, attestation and exact
source-archive verification also passed. Exact public packages and source/byte receipts
are retained under `dist/beta11-registry-publication/verification.json`. This is a registry-testing
release; no Git tag or GitHub Release was created. Full native qualification, real-Host acceptance,
and the consented cohort remain pending; RC and Stable gates are unchanged.

Beta.12 packages the Typst Preview guidance merged in
[PR #249](https://github.com/jxpeng98/CanISend/pull/249). Versioned Codex, Claude and generic
Host instructions (`4.0.5`) and Materials Skill (`4.0.4`) include exact ModernPro CV `2.1.2`
and cover-letter `1.0.3` imports with CV, letter and statement examples. Workspace upgrade
refreshes managed Skills while preserving user-owned Agent files and template edits. Publication
on npm `next`, Cargo and PyPI completed from source `72bd47e8836bf6cb0e18d003f05373fd9afeaf22` in
[run 37375311170](https://github.com/jxpeng98/CanISend/actions/runs/37375311170); all 13 enabled build, publish and installation jobs passed.

- npm `canisend@1.0.0-beta.12` has OIDC provenance; `next` points to this version and `latest`
  remains Beta.3. The exact retained candidate matches the public tarball, SHA-256
  `666d361176306f5ab4ec3ee9016035c7f9cace02924ce194bcbe2d5d9d260cea`.
  Independent signature and attestation verification passed.
- Cargo published `canisend` and seven dependency crates at `1.0.0-beta.12`. Exact candidate
  checks, registry checksums, locked clean installation, Workspace health and nine MCP protocol
  tests passed. All eight independent archive/VCS readbacks bind the source above; the public
  `canisend` checksum is `726cefa45c0df3023c63e16c6b929b081b71711788c7239fa7b74ecbb89670de`.
- PyPI `canisend==1.0.0b12` has three wheels matching the retained CI candidates and public hashes.
  Exact-byte and fresh-install checks passed on all three native platforms.

| PyPI wheel | SHA-256 |
| --- | --- |
| `canisend-1.0.0b12-py3-none-macosx_11_0_arm64.whl` | `b3dc372459c4dd5c17e47b892d3ad64996f443deb3ff334012edee65ab708555` |
| `canisend-1.0.0b12-py3-none-manylinux_2_35_aarch64.whl` | `2483c0fb32f1724d42387ced88c9dc71a7d47a4101f211136ff8889adef28cfa` |
| `canisend-1.0.0b12-py3-none-manylinux_2_35_x86_64.whl` | `7bc21ea322d03cadfcc9cdfb5a7a2a3bf93e4113fb01918e64b35e99b039c270` |

Independent Linux ARM64 npm and PyPI installation/MCP checks passed, and the installed npm
source archive is byte-identical to the exact protected Git archive. Upgrading a public Beta.11
Workspace with the public Beta.12 executable updated all three Host Skill installations, preserved
user-owned Agent/template edits, remained idempotent, and rejected modified managed Skills before
writing. Restoring the pre-upgrade backup into a separate Workspace passed with the old executable;
removing Host resources preserved the Workspace and custom files. Exact receipts are retained under
`dist/beta12-registry-publication/verification.json` and `public-upgrade/verification.json`.

No Git tag or GitHub Release was created. Actual human academic acceptance, current real-Host
qualification, the consented cohort and full signed native qualification remain pending. The new
human trial is prepared separately under `dist/beta12-host-acceptance/`; no user observation is
marked passed. Formal RC and Stable gates are unchanged.

## Beta.15 registry publication

[Registry run 52655540895](https://github.com/jxpeng98/CanISend/actions/runs/52655540895)
published npm, Cargo and PyPI packages on 2026-12-30 from protected commit
`96660aa3d2dd969b781e9fb090617a26ca905dcc`. The [source suite](https://github.com/jxpeng98/CanISend/actions/runs/52655492193)
and [dependency checks](https://github.com/jxpeng98/CanISend/actions/runs/52655492192)
passed.

- npm `canisend@1.0.0-beta.15` is on `next`. The `latest` tag remained on Beta.3.
  The first CI installation encountered a cached 404 after the tag appeared.
  The retry skipped publication and verified the existing package on all three targets.
  The public tarball matched the retained candidate byte for byte.
  A fresh macOS ARM64 registry installation passed signature and attestation checks.
- PyPI published three wheels at `1.0.0b15`. All three matched the retained candidates
  and registry digests. Fresh installation checks passed on all three targets.
- The first Cargo upload failed authentication before publishing any crate. After the
  credential update, the [Cargo retry](https://github.com/jxpeng98/CanISend/actions/runs/52655540895/job/163212192925)
  published all eight crates at `1.0.0-beta.15` from the same commit. Each public archive
  matched its candidate byte for byte. The SHA-256 digests agreed with the crates.io
  index and the Git metadata identified the release commit. A clean locked Linux install
  passed Workspace initialization, integrity checks and all nine MCP protocol tests.

| Public file | SHA-256 |
| --- | --- |
| `canisend-1.0.0-beta.15.tgz` | `719ebb423fd76343bfefab5428a0993d9fbfeca9f11976ced11e98e30ea3720c` |
| `canisend-1.0.0b15-py3-none-macosx_11_0_arm64.whl` | `9df9c1d4a9a7a90ccf4c7c50f126090d0114a80fcd4021c55e51b58c63259320` |
| `canisend-1.0.0b15-py3-none-manylinux_2_35_aarch64.whl` | `9540a934f0678b9c70eaf399717ae52edd1f6dec72d8b23b82bd0413f0c697c4` |
| `canisend-1.0.0b15-py3-none-manylinux_2_35_x86_64.whl` | `ea38b27a9511489758f4d726b74cce17360a4d1bb1e55ffdf115f4e3d85ed9bc` |
| `canisend-1.0.0-beta.15.crate` | `d17c2fda83158c43eebfe8e680220e872e2661936c39e3b3d693715e9545c902` |
| `canisend-app-1.0.0-beta.15.crate` | `8fa0638f7f6493a340dfe50cef72070f965240aa39b9cdb2a477931a5f07b67e` |
| `canisend-contracts-1.0.0-beta.15.crate` | `60e5dcc0f17f41502707a23b7a9e48085478bc7e3bbcbf65c124f77cf253e79d` |
| `canisend-core-1.0.0-beta.15.crate` | `f4980bfee7ff45f5be463c6e03b4bada6895483d5bbf7f69f3d788c70376dc52` |
| `canisend-io-1.0.0-beta.15.crate` | `add7b7ecc5794f5b1132573d60baa5223c0e57ffcda7d6dee80b3f51c6b93ad2` |
| `canisend-mcp-1.0.0-beta.15.crate` | `d20a8a47b41fad0dcdb6821f9957f39b2d782288afff2f9a3c4f74c0e146f56b` |
| `canisend-resources-1.0.0-beta.15.crate` | `cd47020f625f9fad38424f269d88fc3f9528a1bd03cabd91bd2619023e360611` |
| `canisend-store-1.0.0-beta.15.crate` | `99a8f9856145f3868ec892e12a8031b0dfac94575859317db15d149f9b021329` |

This source update keeps academic Pack 1.0.4 for new Applications. Existing Applications
retain their original Pack, templates and approval requirements. The CLI resolves that
exact binding for guarded changes and exports. It checks conflicting academic identity fields
before approval and export. The Materials Skill reads required fields from the bound Pack.

Managed PDF rendering adds the 7,409,988-byte CanISend Han font for common Simplified Chinese
characters and stops on a missing glyph. The external Typst guidance covers long CV lists,
the minimum compiler version and local package verification. Template synchronization checks
the manifest and entry file against the recorded upstream commit. See the
[release notes](release/RELEASE_NOTES.md) for user actions and limits.

All three registry installations on macOS ARM64 passed dual-Pack revision, restart, review,
export, backup and recovery checks. Upgrades from Beta.13 and Beta.14 preserved their
academic Pack versions and user notes. The [installation guide](docs/guides/installation.md)
lists the available versions by channel. Full native and participant acceptance remain open.

## Beta.14 registry publication

[Registry run 48311295032](https://github.com/jxpeng98/CanISend/actions/runs/48311295032) published the CLI from protected commit
`bb3326bc20543a15cee40a523604db616ba1255b` on 2026-12-09. This testing release ships ModernPro CV
2.2.0 and ModernPro cover letter 1.1.0 and upgrades serde_json to 1.0.157.

- npm `canisend@1.0.0-beta.14` was published on `next`. The public tarball
  matches the retained candidate, has a verified registry signature and provenance attestation,
  and has SHA-256 `61a1a31bbfabc3a0d62822257895a6286f6f892210640962ccd75912329b7e11`.
- PyPI published three wheels at `1.0.0b14`. All three public files match their build
  candidates and PyPI digests.
- All eight crates.io archives match their public SHA-256 checksums and carry the release
  commit in their Cargo source metadata.

| PyPI wheel | SHA-256 |
| --- | --- |
| `canisend-1.0.0b14-py3-none-macosx_11_0_arm64.whl` | `07c96df23f2978897cebe71a4d9b51eace66d4eedad4aa30fe882a6656fecfa5` |
| `canisend-1.0.0b14-py3-none-manylinux_2_35_aarch64.whl` | `e96a5a7426b58423225337ea74ad3d348ac6cb7d15cef253c7740e65b37f6033` |
| `canisend-1.0.0b14-py3-none-manylinux_2_35_x86_64.whl` | `f5672eef4480da288af187bb7a5182f5b44073d96fcfa9c06a9cc9648cb63136` |

The release run installed the npm package on Linux GNU x86_64/arm64 and the wheels on those
targets plus macOS ARM64. Fresh macOS ARM64 installations from the public npm package and wheel
passed version, doctor and Workspace checks. The installed Materials Skill pins
`@preview/modernpro-cv:2.2.0` and `@preview/modernpro-coverletter:1.1.0`; its CV, cover letter
and statement examples compiled with Typst 0.15.1 from Typst Universe with an empty package cache.
Upgrading Workspaces created with the published Beta.13 refreshed that guidance, preserved user
edits and rejected an edited managed file before mutation. Existing `templates/` snapshots keep
their original copies.
The exact verification record is `dist/beta14-registry-publication/verification.json`.

## Beta.13 registry publication

[Registry run 46706684055](https://github.com/jxpeng98/CanISend/actions/runs/46706684055) published the CLI from protected commit
`a06770722bf9a07dec0572789a9d774e33ce3d5e` on 2026-12-01. This testing release includes Antigravity
setup, standalone CV drafting and recruiter review for industry applications.

- npm `canisend@1.0.0-beta.13` is on `next`. The public tarball matches the retained
  candidate and has SHA-256 `0f6eeb0bbdf2944dbf444fb7efc2e9263c0f92345da118abe1f1f5adb26bf7fd`.
- PyPI published three wheels at `1.0.0b13`. All three public files match their build
  candidates and PyPI digests.
- All eight crates.io archives match their public SHA-256 checksums and carry the release
  commit in their Cargo source metadata.

| PyPI wheel | SHA-256 |
| --- | --- |
| `canisend-1.0.0b13-py3-none-macosx_11_0_arm64.whl` | `f4d4cd84bcccbf0e257124e0d175d7327e8a68d9224a3514711ed10ba42ee285` |
| `canisend-1.0.0b13-py3-none-manylinux_2_35_aarch64.whl` | `6206ac588c9e826ead3cf6a23f1919ee1e9a7a54d857cbeebff7b43d58a3771a` |
| `canisend-1.0.0b13-py3-none-manylinux_2_35_x86_64.whl` | `9a5566c1c3a9fd0359b2aba7d57b1ba7115101947bde4229a479c9dd6d312da0` |

Fresh Linux ARM64 installations from the public npm package and wheel passed doctor and
the dual-Pack MCP lifecycle. Upgrading a workspace from the published Beta.12 preserved
user edits, rejected a conflicting managed file and allowed recovery from the backup.
The exact verification record is `dist/beta13-registry-publication/verification.json`.
The five-platform native checkpoint and authenticated Antigravity user acceptance remain pending.

## Supported public package scope

Public 1.0 checkpoints contain standalone CLI archives for:

- `aarch64-apple-darwin`;
- `x86_64-apple-darwin`;
- `x86_64-unknown-linux-gnu`;
- `x86_64-unknown-linux-musl`; and
- `x86_64-pc-windows-msvc`.

The public desktop package is Apple Silicon macOS ZIP and DMG. Intel macOS, Windows, and Linux
desktop builds are nonpublishing qualification candidates and do not broaden the support claim.

## Source and candidate gates

Use the smallest verification tier that proves a change. The complete source gate is:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --locked
cargo run -p xtask --locked -- dependencies check
cargo deny check advisories bans licenses sources
cargo run -p xtask --locked -- release status --json
cargo run -p xtask --locked -- release check
```

`release status --json` is a read-only projection. It reports expected source-ahead or stale-stage
evidence separately from hard contradictions and does not authorize publication.

The release workflow builds a future tag once as a nonpublishing candidate. The exact five CLI
archives, macOS ZIP/DMG, manifest, checksums, SBOM, notices, qualification records, and GitHub build
provenance must all bind one reviewed commit. Lifecycle, migration, accessibility, and Agent
evidence are collected against those exact candidate bytes. Promotion later reuses the cached
candidate without recompilation. GitHub build provenance remains part of the exact release unit.

## Community signing and integrity

Community signing is not a publicly trusted publisher identity; it provides artifact-integrity
evidence only. Alpha macOS applications use ad-hoc signatures. Where required by the stage policy,
standalone macOS executables use ad-hoc signatures and Windows uses an ephemeral self-signed
Authenticode certificate. These controls do not provide Developer ID, Apple notarization, a public
timestamp, or SmartScreen reputation.

Users must verify `SHA256SUMS`, the exact release manifest, signing evidence, and GitHub build
provenance. Gatekeeper, Unknown Publisher, or SmartScreen warnings may still occur. Never disable
an operating-system security control globally; use only normal per-application approval after
independent artifact verification. See the
[signing operations guide](docs/release/signing-operations.md).

## Stage gates

- **Alpha.6:** Pack v1, both built-in Pack digests, Agent/Workspace v3 migration, dual-Pack
  semantic parity, retained Academic v2 compatibility, five CLI targets, and Apple Silicon GUI
  must pass exact source, native, lifecycle, accessibility, Agent, integrity, and public-download
  verification.
- **Alpha.7:** Published Workspace v4, Agent v4, new Skills/resources, both Packs in one Workspace,
  connected intake, App/CLI/MCP parity, headless operation, and unsupported-legacy no-mutation
  passed the exact-package gates.
- **Alpha.8:** Published the approved bootstrap usability fixes and repaired sequential-Alpha/Beta
  authority on the same clean v4 boundary. Exact public bytes and provider hosts passed
  independent verification; invited-user evidence remains pending.
- **Alpha.9:** Published the architecture checkpoint with the Store-to-IO production edge removed.
  Exact public bytes, both Packs, render/recovery coverage, and provider hosts passed independent
  verification; invited-user evidence remains pending.
- **Beta:** readiness must be fresh from qualified public Alpha.10 within 24 hours; Workspace v4,
  Agent v4, Skills/resource, operation, approval, and both Pack digests must freeze; and the
  signed/integrity matrix must pass. User cohort evidence starts on public Beta.1 before RC.1.
- **Release candidate:** the feature freeze is active, the current RC is recorded before preparing
  another RC, the Beta-to-RC upgrade and package-manager matrices pass, and final notes/feedback
  bind the latest recorded RC.
- **Stable:** two distinct qualified RC matrices, lifecycle and documentation evidence, reviewed
  support policy, latest-RC feedback, and explicit Stable authorization are complete.

Publication uses an annotated `vVERSION` tag only after the candidate is qualified. A manual
workflow dispatch never publishes. The tag promotion must locate the same unexpired candidate and
must not rebuild product bytes.

## Consumer verification and feedback

Follow the [release verification guide](docs/guides/release-verification.md) before extraction.
CanISend has no default telemetry. Public feedback collection uses only sanitized Issue metadata
and release asset counts; never attach a Workspace, backup, application body, provider payload,
private path, token, certificate, or credential.
