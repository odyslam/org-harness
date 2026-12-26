# Organizational harness

Start with the [principles](docs/FOUNDATION.md#engineering-principles),
[crate map](crates/README.md) and [SDK reuse map](docs/SDK.md). Inspect
the actual consumer, license and installed pin before adding a primitive.

## Place the change

- Generic execution, durability, hands, credentials and hosting belong upstream.
  Add a generic primitive there only when its existing APIs cannot express it.
- Memory, reviewed learning, context, task outcomes and explicit approvals stay
  in the Rust harness. Keep native/WASM behavior aligned. TypeScript owns host
  authentication, routing and marshaling. Keep one inference loop in nanocode.
- Everything runs on Cloudflare. The host Worker is the only deployment, and
  `apps/ui` is hosted only there. The local desk runs the same Rust handler for
  development and credential-free checks, not as a second product or deployment.
- Keep the Rust desk handler headless. `apps/ui` is a separate client. It consumes
  authenticated commands and canonical receipts.
- Preserve public APIs, native provider prompts/tool shapes and existing work.
  Use explicit lifecycle states, caller policy bounds and SDK ownership/actor
  primitives. Surface unsupported, incomplete and uncertain results. Never silently
  expand authority, change account/model, truncate evidence or replay dispatched
  effects. Shared memory grants no access to private transcripts or hands.

## Verify and document

- Verify changes with affected [credential-free checks](README.md#verify). `scripts/check` is the
  native/portable gate. `scripts/check-cloudflare` exercises local workerd and the
  supported backends. Keep artifact/pin integrity checks. Live credentials, paid
  calls, deployments and business actions require separate authorization.
- Keep research, fixtures with personal data and generated artifacts in ignored
  `output/`. Docs describe current behavior. Update capability IDs and
  acceptance gates in place. Leave change history in Git.
  Keep each capability ID in one place. Map a Checked contract once to
  maintained checks or record its SDK owner or excluded behavior under
  [scope decisions](docs/IDEAS.md#scope-decisions). Keep live acceptance
  requirements separate. Run `scripts/check-ledger` after edits. It checks
  guide navigation, local links, JSON examples, SDK references and the
  [dependency diagrams](crates/README.md#workspace-dependencies) against
  workspace manifests. Keep one direct dependency per arrow. Render changed
  Mermaid blocks locally and exercise the documented path with isolated state.
  The [release exercise](docs/CLOUDFLARE.md#release-decision-check) verifies
  integration. Keep [outcome targets](docs/IDEAS.md#organizational-week)
  separate from measured scores.
- When a capability changes, update the owning guide, README entry point and
  [ledger](docs/IDEAS.md#navigate-the-ledger). Distinguish local Team commands,
  Worker routes, private RPC, optional adapters and the preview. Preserve
  prompt packs, task guidance and evaluation prompts as executable inputs.

## Evaluate

- Count every attempted measurement row and failure. Freeze evaluators
  independently. Reruns replace whole cells. Mechanical, semantic, live
  and production acceptance are different claims.
- Use [Nanoeval](docs/SDK.md#offline-nanoeval) for behavioral checks. The
  default `scripts/check-eval` uses scripted transports. Only explicit user
  authorization for live synthetic evaluation permits `scripts/eval-codex`.
  Never point an evaluation at a real workspace or put credentials in a Worker,
  grader, report or commit. Read the [comparison protocol](docs/SDK.md#live-codex-comparison)
  before changing an adapter. Preserve tasks, graders and the attempted-row
  denominator. Keep raw observations in ignored output. Publish aggregates only.
  Check the final native and WASM prompts before spending quota. Repeat complete
  paired matrices on a clean build and verify task checksums and usage against
  SQLite. Keep proposed graders in separate review and report their results
  independently of frozen scores.

## Deliver

- Commit only your work on master, rebase before pushing, never force-push and
  leave a clean tree with nothing ahead of origin. Record why and verification in
  conventional commit messages. Do not publish private research or history.

Changes inside an upstream checkout follow that repository's own instructions,
including simulator, downstream, persisted-format and release gates where required.
