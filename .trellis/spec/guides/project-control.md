# Project control

Accepted ADRs own decisions and the
[1.0 roadmap](../../../docs/superpowers/plans/2026-07-25-1.0-release-roadmap.md) owns ordering.
`Cargo.toml`, `release/*.json`, `docs/contracts/*.json`, tags and exact artifacts own version and
release facts. Correct inconsistent projections; never rewrite historical release evidence or treat
a pending gate as passed. ADR-RN-0023 makes CLI-first, same-device Agent workflows the current
direction; App and cross-device work are deferred.

Work directly on the authorized outcome and ask only for a missing decision or an action outside
existing authority. Reuse the current branch and plan; isolate only conflicting parallel work or
risky experiments. Never change remote protections or force-push around their checks.
`.trellis/tasks/` and `.trellis/workspace/` are historical records, not execution gates.

`xtask source check` and Fast CI validate development; `xtask release check` adds candidate
qualification, feature-freeze, dependency and Host evidence. While the feature freeze is active, a
commit outside its automatic paths needs an exact entry in `release/feature-freeze-exceptions.json`.
macOS builds, tests and packages run locally
([runbook](../../../docs/development/local-macos-validation.md)); [RELEASE.md](../../../RELEASE.md)
owns publication channels. Report local checks, protected CI, artifact qualification and real-user
acceptance as separate facts.
