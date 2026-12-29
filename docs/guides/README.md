# CanISend user guides

Use your own records to prepare an application, review the evidence behind it and export
files locally. CanISend never logs in to a portal, uploads files or submits an
Application for you.

## Get started

1. [Choose an installation](installation.md). Run `canisend version` and `canisend doctor`.
   Registry packages and GitHub downloads can differ. Check the [release record](../../RELEASE.md#current-state)
   for your channel and [verify a native download](release-verification.md) against its own release.
2. [Create a private Workspace](quick-start.md#1-verify-the-binary-and-initialize-once).
   Academic and generic Applications can share it. Each keeps its own Pack version,
   digest, source associations and revision history.
3. [Install the Workspace Skills](agent-integration.md#install-the-v4-host-resources),
   [connect an Agent](agent-integration.md#connect-the-mcp-adapter) and review its
   [permissions](privacy-and-consent.md) before sharing private material.

## Find your next step

| I want to… | Guide |
| --- | --- |
| Prepare a CV without a posting | [Start with a CV](quick-start.md#start-with-just-a-cv) or [edit a standalone Typst file](typst-templates.md) |
| Tailor a résumé or cover letter | [Industry application example](quick-start.md#apply-for-an-industry-role) |
| Prepare a grant or other proposal | [Generic Application](quick-start.md#2-create-a-generic-application) |
| Apply for an academic position | [Academic Application](quick-start.md#3-create-an-academic-application-in-the-same-workspace) |
| Build a profile from scratch | [Profile interview](agent-integration.md#build-a-profile-from-conversation) |
| Review and export | [Guarded workflow](quick-start.md#6-continue-through-one-guarded-mcp-session) |
| Protect or move my work | [Back up and restore](backup-and-recovery.md) · [Upgrade, roll back or uninstall](upgrade-and-rollback.md) |
| Diagnose a problem | [Troubleshooting](troubleshooting.md) · [Known limitations](known-limitations.md) |

## Reference

- [CLI commands](cli-reference.md) and the [Agent v4 contract](../contracts/agent-v4.md)
- [Security assumptions](../security/threat-model.md)
- [Existing desktop interface](desktop-gui.md) — desktop development is paused
