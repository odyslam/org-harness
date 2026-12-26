# Crate layout

Choose the narrowest crate that owns the behavior. The [workspace](../Cargo.toml)
has nine reusable libraries and two host packages. All library targets build
for native and WASM. The local executable, device I/O and optional workflow
wiring use native dependencies. See [architecture and principles](../docs/FOUNDATION.md)
for the runtime view.

## Workspace dependencies

Arrows point from a package to a direct dependency in this workspace.
Names omit `org-harness-`. The facade is `org-harness`, and `crm_core`
denotes `org-harness-crm-core`. Only the native local host selects CRM.
External SDK and development dependencies are outside this diagram.

```mermaid
flowchart TD
    local --> desk
    local --> workbench
    local --> facade
    local --> crm
    cloudflare --> desk
    cloudflare --> workbench
    cloudflare --> facade
```

The host packages above select the reusable libraries below. Both hosts
depend directly on the workbench as well as on the shared desk.

```mermaid
flowchart TD
    crm --> crm_core
    crm --> runtime
    crm --> core
    crm_core --> core
    desk --> workbench
    desk --> runtime
    workbench --> runtime
    facade --> claude
    facade --> nanocode
    facade --> runtime
    facade --> core
    claude --> runtime
    claude --> core
    nanocode --> runtime
    nanocode --> core
    runtime --> core
```

[`scripts/check-ledger`](../scripts/check-ledger) compares these arrows with
the member manifests. [`scripts/check-foundation`](../scripts/check-foundation)
checks the actual dependency boundary on both targets, including the desk's
isolation from provider adapters.

## Source map

| Package | Change here | Follow the contract |
| --- | --- | --- |
| [`org-harness-core`](core/harness/src) | Identity, session snapshots, scoped records, persistence, revisions and transitions | [Memory](../docs/ORGANIZATION-MEMORY.md), [actions](../docs/ACTIONS.md), [tasks](../docs/TASKS.md) |
| [`org-harness-runtime`](runtime/harness/src) | Brain, native guard policy, discovery, history, review and typed tools | [Composition](../docs/BRAIN.md), [prompts](../docs/PROMPTS.md) |
| [`org-harness-desk`](runtime/desk/src) | Team commands, roles, spaces, catalog review, task and alarm decisions | [Local API](../docs/LOCAL-DESK.md), [hosted controls](../docs/CLOUDFLARE.md#worker-and-adapter-coverage) |
| [`org-harness-nanocode`](integrations/nanocode/src) | Guarded backend composition, hand definitions and public-text projection | [Backend support](../docs/BACKENDS.md) |
| [`org-harness-claude`](backends/claude/src) | Claude-specific compatibility entry points | [SDK hooks](../docs/SDK.md#why-the-current-pins-use-forks) |
| [`org-harness-workbench`](integrations/workbench/src) | Offline scratch computation, bounded file transfer and attachment control | [Workbench](../docs/WORKBENCH.md), [deliverables](../docs/DELIVERABLES.md) |
| [`org-harness-crm-core`](workflows/crm-core/src) | Optional collection, day coverage, plan and receipt contracts | [CRM evidence](../docs/CRM.md#confirmed-complete-day-summaries-and-writer-handoff) |
| [`org-harness-crm`](workflows/crm/src) | Source, tool and designated writer adapters | [CRM recovery](../docs/CRM.md#recovery) |
| [`org-harness`](org-harness/src/lib.rs) | Public re-exports. Keep existing paths stable. | [Integration tests](org-harness/tests) |
| [`org-harness-local`](../apps/local/src) | Native SQLite host, loopback API, credentials, budgets and workers | [Mode selection](../docs/LOCAL-DESK.md#choose-a-mode) |
| [`org-harness-cloudflare`](../apps/cloudflare/bridge/src) | Portable endpoints and WASM command decoding | [Cloudflare ownership](../docs/CLOUDFLARE.md#ownership) |

## Follow a change across layers

- A new task wait starts with [state](core/harness/src/tasks/mod.rs),
  then [task tools](runtime/harness/src/tasks/tools.rs) and
  [Team controls](runtime/desk/src/task.rs). The [organization scheduler](runtime/desk/src/task/schedule.rs)
  and [private scheduler](runtime/desk/src/alarm.rs) each use a nanocode
  `WakeIndex`. The host delivers alarms.
- A new model tool needs a real [installation](runtime/harness/src/brain.rs),
  [catalog contract](../docs/CATALOG.md) and [conditional guidance](core/harness/src/prompt/workflow.rs).
  Verify the final request and denial path. [Packs](../packs) and
  [task instructions](core/harness/src/prompt/task_v1.md) are executable inputs.
- [Cloudflare adapters](../apps/cloudflare/src) translate calls. The
  [example Worker](../apps/cloudflare/host) chooses which routes to install.
  The [preview](../apps/ui) is a separate client.
- [Portable traces](../checks), [Worker checks](../apps/cloudflare/checks)
  and [frozen tasks](../evals) live outside the production path. See the
  [verification map](../docs/IDEAS.md#verification-map) for their coverage.
