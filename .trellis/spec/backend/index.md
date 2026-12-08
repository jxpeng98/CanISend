# CanISend engineering rules

Judgment that checks cannot enforce. Crate edges are locked by
`docs/architecture/rust-native/workspace-dependency-policy-v1.json`; schemas, resources, operation
parity and release truth are checked by `cargo run -p xtask --locked -- source check`.

## Layers

- Put each rule once, in the lowest owning crate. CLI, MCP and desktop translate transport and call
  the `canisend-app` facade; they do not re-implement policy or add a host-specific workflow engine.
- Add no compatibility path, abstraction, dependency or test matrix for speculative future use.

## Storage

- Bind SQL parameters; never interpolate user-controlled values.
- Verify expected revisions inside one immediate transaction and commit once; publish filesystem
  projections only after the commit.
- Migrations are append-only. Never open or mutate an unsupported Workspace version, and never
  delete a Blob that audit or recovery may still need.

## Errors and output

- Keep errors typed at their owning layer and classify once in `canisend-app`; adapters preserve the
  code, retryability, no-mutation behaviour and remediation of `ApplicationFailure`.
- Fail closed before mutation at version, path, consent, integrity and revision boundaries. Stale
  revisions, replayed tokens and denied consent are expected typed failures.
- No telemetry, logging framework or hidden network reporting. Never record Profile, advert,
  Evidence, Deliverable or transcript bodies, credentials, or private Workspace paths in
  diagnostics or evidence.

## Tests and review

- One invariant has one primary test owner at its lowest layer; other adapters get a wiring smoke.
  Trust-boundary, consent, data-loss, recovery and release-integrity changes keep one positive and
  one negative regression.
- Use explicit synthetic fixtures. Never fabricate release records, fake the clock or weaken a
  validator to unblock CI.
