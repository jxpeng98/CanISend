<p align="center">
  <img src="assets/canisend-logo.svg" alt="这也能投 logo" width="132">
</p>

<p align="center">
  <a href="https://github.com/jxpeng98/CanISend/actions/workflows/fast-ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/jxpeng98/CanISend/fast-ci.yml?branch=main&label=Fast%20CI" alt="Fast CI status"></a>
  <img src="https://img.shields.io/badge/license-GPL--3.0--only-green" alt="GPL-3.0-only license">
</p>

# 这也能投 / CanISend

Turn an application brief and your own records into reviewed documents. Work with **Codex or
Claude Code** to understand requirements, prepare drafts supported by your evidence, and export
local files for you to submit.

CanISend supports academic jobs and general applications such as grants and proposals. Your
workspace keeps sources, drafts and review history together so you can resume later. PDF
rendering, templates and fonts are built in.

## Install

### npm — macOS Apple Silicon or Linux GNU x86_64/arm64

Requires Node.js **22.14 or newer**. Install the current testing release:

```sh
npm install -g canisend@next
canisend version
canisend doctor
```

`next` tracks testing releases; the default `latest` tag may be older.
Beta.14 is the current independently verified registry release.
The package includes the native CLI and its resources; no Rust toolchain is needed.

Other ways to install this testing version:

- **Cargo:** `cargo install canisend --version 1.0.0-beta.14 --locked` (requires Rust 1.97+ and native build tools).
- **PyPI, macOS Apple Silicon or Linux GNU x86_64/arm64:** `python -m pip install canisend==1.0.0b14` inside a virtual environment. No Rust toolchain is needed.

See [installation options](docs/guides/installation.md) for setup and upgrade commands.

### Download a binary — macOS, Linux or Windows

These direct downloads are from [GitHub Release v1.0.0-beta.1](https://github.com/jxpeng98/CanISend/releases/tag/v1.0.0-beta.1),
an older native release than npm `next`. They require **no Node.js, Python or Rust installation**.

| Platform | Download |
| --- | --- |
| macOS Apple Silicon | [ARM64 · tar.gz](https://github.com/jxpeng98/CanISend/releases/download/v1.0.0-beta.1/canisend-1.0.0-beta.1-aarch64-apple-darwin.tar.gz) |
| macOS Intel | [x64 · tar.gz](https://github.com/jxpeng98/CanISend/releases/download/v1.0.0-beta.1/canisend-1.0.0-beta.1-x86_64-apple-darwin.tar.gz) |
| Linux x64, glibc | [x64 · tar.gz](https://github.com/jxpeng98/CanISend/releases/download/v1.0.0-beta.1/canisend-1.0.0-beta.1-x86_64-unknown-linux-gnu.tar.gz) |
| Linux x64, musl / static | [x64 · tar.gz](https://github.com/jxpeng98/CanISend/releases/download/v1.0.0-beta.1/canisend-1.0.0-beta.1-x86_64-unknown-linux-musl.tar.gz) |
| Windows x64 | [x64 · zip](https://github.com/jxpeng98/CanISend/releases/download/v1.0.0-beta.1/canisend-1.0.0-beta.1-x86_64-pc-windows-msvc.zip) |

Download [SHA256SUMS](https://github.com/jxpeng98/CanISend/releases/download/v1.0.0-beta.1/SHA256SUMS)
from the same release and follow the [verification steps](docs/guides/release-verification.md).
Extract the archive, put `canisend` (`canisend.exe` on Windows) on your `PATH`, then run
`canisend version` and `canisend doctor`. See [installation details](docs/guides/installation.md)
for checksum commands, platform selection and signing information.

## Start with Codex or Claude Code

Create a private folder and install the built-in Skills with the current testing CLI.

```sh
canisend -w ./applications ws init --host codex
```

Use `--host claude` for Claude Code. Open `./applications` in your Host. For managed
review and local export, run the printed MCP command from that folder and reconnect.
If your older binary lacks `init --host`, run `workspace init` and then
`host setup --host codex` with the same `--workspace ./applications`.

**Share the brief and whatever records you have.** Start with one request in your language.

> Use CanISend to prepare the documents in this brief from my notes. Flag missing facts and show me the drafts.

| If you want… | Try asking… |
| --- | --- |
| A checklist | “I only have the posting. Which documents and examples should I gather?” |
| One document | “Turn these notes into a one-page CV for a research role.” |
| A complete application | “Check the grant call, draft the narrative and budget note, review them together and ask before exporting PDFs.” |
| A revision | “Continue my fellowship application. Update the statement for the new word limit and keep the original export.” |

You can request feedback alone or ask to build a profile through conversation. Return
to the same folder to continue. See the [quick start](docs/guides/quick-start.md) for
examples, other Hosts and [standalone PDF requirements](docs/guides/quick-start.md#start-with-just-a-cv).

CanISend never logs in, uploads or submits applications. Workspace data stays local; material
you share with an AI Host is subject to that Host's data settings.

## Upgrade

Back up your workspace, then install the newer npm version or replace the downloaded binary.
Upgrade each workspace using the new executable:

```sh
canisend --workspace ./applications workspace backup ./applications-backup
# Install the new version, then:
canisend --workspace ./applications workspace upgrade
canisend --workspace ./applications workspace check
```

Use a new backup directory each time. Reconnect your Host and update its MCP registration if
the executable path changed. Upgrade detects existing project Skills, updates managed files,
and restores missing ones. It stops on local edits so you can preserve and resolve them.
Use `--host` with `codex`, `claude`, `antigravity` or `generic` to select a Host. Global Skills use
`host setup --host HOST --scope global`. Built-in templates update
with the CLI; existing applications retain their bound template version and history.
See [upgrade and recovery](docs/guides/upgrade-and-rollback.md).

For standalone CV, cover-letter and statement templates, check `typst --version`. The current
ModernPro packages require Typst 0.15.0 or later. Follow the [template guide](docs/guides/typst-templates.md)
to verify an offline package or split a long CV entry across pages. Upgrading Skills leaves
your existing Typst drafts untouched. Managed PDFs use the built-in compiler.

## Current status

The checked-in source version is `1.0.0-beta.15`, an unpublished local candidate. It lets you
continue approvals and exports with an application's original Pack after an upgrade. If an
academic draft has conflicting names, check the evidence, keep the verified `candidate-name`,
remove conflicting `name` or `applicant-name` fields and review the revised draft.
Managed PDFs gain offline support for common Simplified Chinese characters. If a character
cannot be displayed, rendering stops and reports the page. See the [candidate notes](release/RELEASE_NOTES.md).

Beta.14 remains the published testing version on Cargo, npm `next` and PyPI (`1.0.0b14`).
The npm package and PyPI wheels support macOS ARM64 and Linux GNU x86_64/arm64.
The CLI supports shortcuts such as `ws`, `app` and `-w`, and `--text` for readable output through
pipes. See the [command reference](docs/guides/cli-reference.md).

The optional **Auto approval** checkbox on routine confirmation forms lets you authorize work on
one application for up to 60 minutes per connection. Include a Profile Source once to process
and associate its evidence without repeated prompts. New private sources and exports still ask;
reconnecting returns to individual prompts. See [approval modes](docs/guides/agent-integration.md#connect-the-mcp-adapter).
Manual requests combine their permissions in one form, with readable text and normal paragraphs.
The latest publicly qualified checkpoint is `v1.0.0-beta.1`; npm testing releases are a
separate channel. CLI development is active; GUI work and full native qualification are paused.
See [release status](RELEASE.md) for exact versions, artifacts and remaining gates.

## Guides and support

- [Find a guide by task](docs/guides/README.md) · [CLI commands](docs/guides/cli-reference.md) · [Troubleshooting](docs/guides/troubleshooting.md)
- [Privacy and consent](docs/guides/privacy-and-consent.md) · [Backup and recovery](docs/guides/backup-and-recovery.md)
- [Known limitations](docs/guides/known-limitations.md) · [Report a problem](https://github.com/jxpeng98/CanISend/issues)
- [Contributing](CONTRIBUTING.md) · [1.0 roadmap](docs/superpowers/plans/2026-07-25-1.0-release-roadmap.md)

<details>
<summary>Development</summary>

<img src="https://img.shields.io/badge/Rust-1.97%2B-orange" alt="Rust 1.97+">

A domain-neutral Rust kernel enforces evidence, consent and recovery rules.
The built-in Packs are `org.canisend.generic-application` and `org.canisend.academic-job`.
Build only the CLI with `cargo build --release --locked -p canisend`; use
`cargo run -p xtask --locked -- source check` for the shared source gate.

</details>

Licensed under [GPL-3.0-only](LICENSE). Downloads include license texts and
[third-party notices](THIRD_PARTY_NOTICES.md).
