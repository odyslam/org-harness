# Capability ledger

**Finish Partial rows first.** The remaining engineering gates are hosted
disposable inputs, shared execution and cleanup, worker recovery,
and proactive attention. Keep human assessment, live provider verification
and upstream qualification separate from credential-free checks.

| Scope | Checked | Partial | Open | SDK | Intentional | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Foundation | 66 | 21 | 10 | 3 | 3 | 103 |
| Shared spaces | 5 | 3 | 0 | 0 | 0 | 8 |
| Backend portability | 6 | 2 | 0 | 0 | 0 | 8 |
| Optional CRM | 11 | 2 | 0 | 0 | 0 | 13 |

The [build queue](#current-open-foundation-gates) separates unfinished
engineering from validation and optional adapters. Rows vary in size.
The [backend dependencies](#backend-portability), [CRM example](#optional-workflow-example-bounded-crm)
and [research findings](#research-to-implementation-reconciliation) are separate.

Use the [implementation order](#implementation-order) for sequencing,
the [verification map](#verification-map) for the checks and the
[paired Codex results](#live-codex-comparison) for historical model evidence.

| What works today | Where the evidence stops |
| --- | --- |
| Native guards inject current memory and task state. Reviewed procedures, account identity, server guidance and selected import references survive scripted compaction. | Four native backends and local workerd fixtures. The example Worker serves Claude and Codex. One-time binary inputs and recovery during compaction remain open. |
| The example Worker supports paged private recall in foreground chat. Local history stays separate. | Scripted Codex recovered an earlier turn after a Worker restart. Recall quality on conflicting evidence and production routing remain unverified. |
| Shared notes have explicit audiences, revision checks and publication receipts. Hosted private review starts paused and can run on a schedule. | Linked private sessions compare suggestions for the same note. A member resolves conflicts and approves a separate copy. Semantic matches across different note IDs remain unverified. |
| The example Worker routes owner task delegation, one-shot event signals, answers, timed follow-ups and acceptance. Team commands also expose draft editing and copy endorsement. | Owner task flow checked with scripted Codex. Endorsing copy cannot send it. The optional aggregate quota survives a local process restart. Provider webhooks and production recovery remain open. |
| Members can post attributed space messages, edit versioned documents and answer or accept existing tasks. The local desk can answer an explicit mention. | Hosted space agents, dispatch and deletion of native transcripts remain gated. Space draft review requires an explicit host grant. |
| The example Worker can check a GitHub issue, refresh changed evidence and revise a private artifact by ID. | Scripted Codex and synthetic GitHub responses. Live account access, autonomous source choice and human assessment remain open. |

Rust applies organizational policy inside nanocode’s inference loop.
The [matched forks](SDK.md#why-the-current-pins-use-forks) still supply
generic lifecycle and hosting capabilities. Upstream release qualification,
deployment and effectiveness on real work remain separate gates.

## Status meanings

- **Checked:** the named mechanical contract has credential-free automated checks. This does not establish model effectiveness or production readiness.
- **Partial:** working pieces exist, but the row's full behavior or integration remains incomplete.
- **Open:** no working application implementation of the described behavior.
- **SDK:** reuse nanocode's existing primitive. Its availability alone does not prove application integration.
- **Intentional:** retain the useful lesson without copying unsafe, dormant, incompatible or unproven mechanisms, or defer presentation explicitly outside this backend scope.

Default checks use scripted models. A schema, prompt or available SDK primitive
alone cannot close a row. Live model quality, deployment and business outcomes
need separate evidence.

- **Finish** marks a missing implementation or host integration.
- **Validate** marks an existing path that needs representative use or fault testing. Change behavior only if that check reveals a gap.
- **Adapter-only** assigns the remaining work to an enabled integration.

The [queue by ID](#current-open-foundation-gates) also lists explicitly
planned Open items. Run `scripts/check-ledger` after changing a row. The check catches structural
drift. Review the evidence before changing a status.

## Current open foundation gates

Each Partial foundation ID appears once below. Planned Open items appear
separately. A09 covers the portable writer contract. Provider-specific
implementations stay with their adapters.

| Decision | Count | IDs |
| --- | ---: | --- |
| Finish S3, continuity and learning | 1 | P12 |
| Finish S4, durable execution | 3 | C10, T10, T11 |
| Finish S5, attention | 4 | M10, C06, C07, C11 |
| Validate with representative work | 8 | F01, F07, F08, M05, M08, A10, T02, B18 |
| Adapter-only | 5 | F03, P15, A08, B03, B07 |
| Planned Open | 2 | M09, M18 |

The [scope decisions](#adjacent-open-items-scope-decisions) explain the
remaining Open and SDK rows. Space work S04, S05 and S07, optional workflow gaps
W02/W09, upstream qualification G04/G05 and G08 deployment stay outside this queue.

## Architecture rule

Use the [SDK reuse map](SDK.md#reuse-boundary-across-the-upstream-organization)
and [pinned build inputs](SDK.md#pinned-build-inputs) before adding a primitive.
Check the license, installed API and both build targets. The SDK guide owns
the revision numbers.

| Layer | Existing primitives | Application responsibility |
| --- | --- | --- |
| Nanocode Rust core/runtime | SQL, gate log, query projection, lifecycle hooks, inbox, subagents, Code Mode, hands | Add a generic primitive only when these cannot express the contract. No application-specific policy in the SDK. |
| Rust organizational harness | `Brain`, scoped stores, `HarnessPolicy`, portable `org-harness-desk` controls, backend adapters, task permits, history policy | Memory, source authority, executive guidance, review, task and attention semantics |
| Cloudflare host | SDK Cloudflare `Session.run`, SQL, Plans and Durable Object storage/RPC | Authenticated admission, object routing, secrets, deadlines, scheduling and transport. Decisions remain in Rust. |
| Presentation (separate project) | Optional local preview in `apps/ui` | Both backend hosts serve JSON. Clients consume canonical commands and receipts. Human approval cannot be inferred from client text or model output. |

Cross-session history composes existing `SqlGates`, `GateLogIndex` and `LogQueryTools`.
It needs no new SDK inference loop, transcript format or TypeScript memory implementation.
The organization object stores bindings and shared knowledge. Private session objects own native transcripts.

The foundation and optional workflow dependency boundaries are described in
`docs/FOUNDATION.md`. CRM is an example adapter, not the acceptance target for
organizational behavior. Generic evidence extraction has no connector, local
account, source-day or business-destination requirement.

## Foreground operation

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| F01 | Own the useful business result, not merely explain it. | [Operating instructions](../packs), versioned [roles](../crates/runtime/desk/src/roles.rs) and the native operator. [B04](#current-evidence) checks a scripted brief revision. | Partial | **Validate.** Run a bounded organizational goal through the existing native operator and inspect its useful artifact/effect and precise blockers. Keep the role policy; do not build a second goal controller or score confident prose as success. |
| F02 | Read the user's actual procedures rather than invent a new workflow. | Rust versioned `catalog`, `ProcedureRegistry`, `ContextSnapshot`; metadata discovery and exact-revision reads in native loops | Checked | Host admission must supply the actual approved project/runbook content; no filesystem crawler or automatic execution of procedure-like memory. The [matched case](#live-codex-comparison) checks selected account and procedure delivery. Real connector coverage and compliance remain separate. |
| F03 | Structured sources first; browser fallback for missing capability. | Host-reviewed account/capability catalog, exact installed tool contract validation and explicit health | Partial | **Adapter-only.** S1 admission is implemented; each installed source/browser adapter must bind the actual account, health, schema, coverage and host grant. Browser fallback and every connector are not foundation deliveries. Catalog metadata cannot authenticate an account or install a tool. |
| F04 | General computation, file joins and scripts complement business tools. | [Rust staging](../crates/integrations/workbench/src/artifacts.rs) resolves exact private files and validates a single named output, then saves by revision with readback. Nanocode supplies scratch, shell and remote calls. | Checked | [Local](../apps/local/src/backend/checks.rs) and [hosted](../apps/cloudflare/checks/hand.ts) checks exercise direct tools and Code Mode, including restart on the Worker. Pi supports local computation only. No persistent terminal or automatic redispatch. |
| F05 | Inspect failures, repair arguments and continue useful work. | Nanocode returns unsupported calls. The [Rust issue adapter](../crates/runtime/harness/src/evidence/github.rs) gives argument and refresh guidance. [Scripted Worker recovery](../apps/cloudflare/checks/github.ts) continues with private readback after a denied read. | Checked | [Portable checks](../checks/github-contract.rs) reject malformed inputs. The installed adapter exercises stale IDs, changed issues, missing tools and denied access. Automatic retries and authority expansion are excluded. M05 covers independent judgment and P15 covers other adapters. |
| F06 | Return useful files/URLs through a deliverable interface. | [Scoped artifacts](DELIVERABLES.md#opaque-binary-delivery) support bounded, opaque uploads, integrity inspection and exact private download. Both hosts use the same Rust Team operations. | Checked | [Local HTTP](../scripts/check-team) and [Worker HTTP](../apps/cloudflare/checks/host.ts) check private scope and restart. No external link is fetched or marked verified by delivery. No public URL or format viewer. |
| F07 | Progress by meaningful phases; self-contained evidence-backed handoff. | Role packs, public turn progress and task outcomes. The [brief check](#current-evidence) inspects the resulting document. | Partial | **Validate.** Have a human assess a long workflow for meaningful progress, usable handoff, evidence and unresolved work. Role packs and task outcomes exist. No extra progress agent or mandatory phase machine without an observed failure. |
| F08 | Completion is proportional readback, not exit status or enqueue acknowledgment. | Action receipts and task states | Partial | **Validate.** Run a permitted effect through its adapter and compare the intended fields and requested source coverage. Generic receipts and task states exist; mocks are not live acceptance. Do not turn this into a universal business-success verifier; adapter receipts remain A08. |
| F09 | Concrete follow-up proposals instead of vague offers. | [Source-backed proposals](TASKS.md#source-backed-proposals) use a private import revision, exact excerpt, scoped task lookup and atomic creation guard. | Checked | [Portable checks](../checks/catalog-contract.rs) exercise conflicting edits, a second session, pause and title collisions. [Hosted Codex fixture](../apps/cloudflare/checks/host.ts) observes an unstarted private task. Semantic relevance needs human judgment. T04 owns start and C11 recurrence. |

## Prompt and loop

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| P01 | Preserve native model/tool loop and authentic upstream prompts. | Nanocode Rust backends; `integrations/nanocode` and compatible Claude adapter | Checked | Broader live model compatibility and matched work quality |
| P02 | Layer operating policy separately from native prompts. | Pinned role revision, stable workflow before bound data, session cache key and native/hosted Codex wire checks. See [prompt reuse](PROMPTS.md#prompt-reuse). | Checked | Provider cache hit rates under diverse sessions and live department packs |
| P03 | Inject current scope/account/date and relevant indices on admitted input. | Nanocode `LoopGuard` turn start, `TurnContextSource` and `Brain` supply current context. The Claude compatibility path uses `UserPromptSubmit`. | Checked | Real connector metadata; hosted foreground has bounded current-authority provider egress, while hosted task hooks/egress check admitted events; aggregate budgets and crash-boundary qualification remain open |
| P04 | Preferences are pinned; live memory is separately refreshed. | Rust complete personal preference snapshot and fingerprint; per-turn additions/changes/removals check plus every selected memory revision, independent of index pagination | Checked | Legacy string preferences are explicitly unreviewed; catalog-backed platform voice/procedure refresh is checked in P05/F02/P10. No erasure of retained prompt/history text |
| P05 | Writing voice belongs to the right user/platform. | Rust catalog platform selection references pinned personal preference revisions; drift and reviewed replacement use existing memory | Checked | Real writing quality remains unverified. No voice database, automatic style learning, shared personal voice or silent preference refresh. |
| P06 | Instructions must match the installed tool mode and schemas. | `ContextSnapshot::tool_guidance`, installed names and catalog pin, conditional turn guidance and direct indexed reads ([paired evidence](#live-codex-comparison)) | Checked | New connector direct/Code Mode contracts must receive boundary checks |
| P07 | Pre-tool hooks enforce identity and current authorization. | `HarnessPolicy`, native Rust loop guards and compatible Claude hook bridge | Checked | Portable reviewer now checks source/attempt/membership at tools and every provider request; future host capabilities and recovery paths must participate |
| P08 | Conditional Stop policy enforces durable task handoff, not universal criticism. | `HarnessPolicy::task`, native blocking stop guard | Checked | Hosted task permits are connected; broader crash-boundary and real host/provider acceptance remain |
| P09 | Hook failures fail closed; interrupted hooks are not silently repeated. | [Pinned SDK](SDK.md#why-the-current-pins-use-forks) lifecycle receipts and simulator checks. [Composition](../crates/org-harness/tests/backend.rs) rejects missing guard support. | Checked | Production recovery at each phase and SDK-wide release qualification remain open under G04. |
| P10 | Configuration changes need effective refresh, not new wrapper objects. | Rust catalog pins account/configuration, procedure bodies, capability descriptions/schemas and exact backend/model; installed-contract check and current-authority hooks/egress | Checked | Actual native next-call/restart checks cover reviewed replacement, not hot swap. Hosts still own tool-mode/effort, secrets, routing and transports; a newly exposed setting must receive its own effective-change check. Old sessions/tasks fail closed after catalog drift, never rewrite history. |
| P11 | Compaction restores selected procedure, identities and unresolved work. | [Bound identities and fresh session references](PROMPTS.md#session-continuity), local manual compaction and hosted automatic compaction across all four backends | Checked | Synthetic transport. Next-turn references do not establish immediate mid-turn restoration of dynamic state, real summary quality or crash recovery during compaction. |
| P12 | Attachments, server instructions and task reminders are effective context. | [Selected imports](PROMPTS.md#selected-documents), [reviewed account guidance](CATALOG.md#server-guidance) and task references survive compaction. [Disposable inspection](PROMPTS.md#disposable-attachment-inspection) uses portable Rust admission and one tool-free local nanocode turn. | Partial | **Finish S3.** Provide a disposable hosted execution path. The pinned Worker submits through durable gates. Do not put transient input, extracted text or output in session SQL, history, review or organizational memory. Native/WASM input parity does not prove hosted execution. |
| P13 | Optional advisor calls are explicit, not a mandatory critic. | Native model/tools can compose bounded helpers | Intentional | No hidden universal critic; the application helper interface is tracked separately in B18 |
| P14 | A reviewed replacement creates a new immutable session, not a rewritten conversation. | Local and hosted Rust session APIs; `SessionRegistry::prepare/claim_start`, stale review rejection and same-ID receipt recovery | Checked | H06 covers bounded discovery and history scans. C05 pages private receipts at an exact revision. A startup claim cannot prove model completion. |
| P15 | Small pre-tool repairs reduce friction without inventing authority. | Installed-tool guidance and typed repair errors | Partial | **Adapter-only.** Keep generic typed errors and installed-tool guidance. Implement path/schema/skill argument repairs only inside an enabled adapter after a demonstrated failure, with observable repaired arguments. Exclude a central permissive rewrite layer or account/permission guessing. |

## Memory and learning

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| M01 | Keep transcripts, sources, semantic memory, preferences, actions and attention distinct. | Separate Rust stores and private session gate logs | Checked | Retention/deletion across backups and future connectors |
| M02 | Shared organizational knowledge with narrower project/personal boundaries. | `core/harness/src/organization`, scoped memory access | Checked | Production identity; multiple project memberships per principal |
| M03 | Default reusable knowledge to organization scope only with publication authority. | Local and authenticated hosted review APIs; explicit audience, separately saved copy and Rust approval | Checked | Human sanitization and live deployment remain unverified; no automatic raw transcript publication |
| M04 | Index first, retrieve relevant bodies, avoid universal note injection. | Memory index pages, `memory_search`, `memory_read` | Checked | Retrieval relevance and semantic recall on real tasks |
| M05 | Mutable facts require fresh source verification. | Observation and save times, source tools and [current issue lookup](#current-evidence) against an older note. | Partial | **Validate.** Check that the agent independently refreshes stale facts and reports unavailable evidence honestly. Live reads belong to authorized source adapters. |
| M06 | Preserve provenance and distinguish inference from observation. | Note provenance, exact source revisions, uncertainty | Checked | Retained provenance is metadata, not authentication of an external source or proof that an interpretation is true. Semantic extraction quality and external source identity remain unverified. |
| M07 | Correct existing concepts, keep index consistent, verify persisted result. | Local typed revision-targeted proposals; hosted human-selected target inspection, saved edits, CAS correction, index/readback and receipt reconciliation | Checked | The member approves a separate copy at an exact revision. M13 covers suggested targets. M08 and M11 cover quality and consolidation. |
| M08 | Prefer no learning over weak guesses; review before publication. | Bounded reviewer, `org_learning_propose`, candidate review | Partial | **Validate.** Assess grounded learning, missed corrections, weak-signal abstention and contradiction handling with human-labeled examples and later authorized real-model runs. Publication controls are implemented; no amount of fixture coverage proves semantic precision/recall. |
| M09 | Learn narrowly on connection from the exact account. | Imported-source review foundation | Open | **Planned Open.** Require opt-in sampling from one authorized account. Reconnect must not renew consent or publish anything. |
| M10 | Learning and heartbeat activation are independent; opt-out stays disabled. | Independent local toggles; authenticated `memory_review` starts paused per private foreground session and checks revisions on enable and pause | Partial | **Finish S5.** Carry the existing independent learning/attention controls through connection events and hosted schedulers. Explicit disablement must survive reconnect, restart and changed accounts. Reuse controls, not another settings service; enabling one cannot enable the other. |
| M11 | Periodic review consolidates corrections with a lock and incremental cursor. | [Rust coordination](../crates/runtime/harness/src/memory/hosted/consolidation.rs) compares pending corrections for one member, project and account. [Linked sessions](CLOUDFLARE.md#joint-correction-review) keep their own cursors. One coordinator checks current notes and source revisions on its review schedule. | Checked | [Worker checks](../apps/cloudflare/checks/review.ts) cover exclusive ownership, interruption, competing and stale proposals, pause before release and reviewed readback. Exact note IDs only. No automatic semantic merge or publication. M08 covers quality. |
| M12 | Interrupted review is incomplete, not successfully empty. | A dispatched review needs source, memory, finish and completion receipts. A complete window with no eligible human input advances without a model attempt. Incomplete or unverified input cannot advance. | Checked | [Review checks](../checks/intent-contract.rs) cover generated-only and unverifiable windows. [Worker checks](../apps/cloudflare/checks/review.ts) cover interruption, timeout, pause and revocation. Production faults and monetary reconciliation remain open. |
| M13 | Semantic memory types describe concepts, not the connected app. | Local and [hosted](CLOUDFLARE.md#hosted-proposal-review-api) review use `LearningTarget`. A hosted correction needs a read of the exact space, note, revision and kind, a human excerpt and a conflict explanation. | Checked | [Native/WASM contract](../checks/review-contract.rs) rejects unread, changed, forgotten and mismatched targets. The host rereads before staging. A private suggestion grants no publication authority. Human assessment of the match remains under M08. |
| M14 | Learn from genuine human input. Historical instructions grant no current authority. | [Human evidence](#human-evidence) matches nanocode gate IDs, roles and text to private chat or local CLI receipts. Hosted proposals require an exact excerpt. | Checked | Applies to supported private learning inputs. The contract writes keyed changes directly to gates. No endpoint submits edits or steers. No shared-space review or automatic recovery of unverifiable legacy inputs. |
| M15 | Sources may be incomplete, unavailable or checked-empty. | `evidence.rs`, source coverage and pagination checks | Checked | Apply same contract to every live adapter and sweep |
| M16 | Retrieve authorized notes by relevance and check freshness at use. | Scoped index and body reads, current membership checks and pinned revision checks. | Checked | Evaluate relevance and hosted scaling on real work. The initial index is a bounded page. |
| M17 | Contact lookup is separate from relationship/context learning. | No contact store | Open | Stable account-qualified identities, ambiguity and safe deduplication |
| M18 | Connector-specific learning can improve a reusable guide. | Procedure notes, no connector-guide writer | Open | **Planned Open.** Require an evidence-backed procedure revision, human review and visible refresh. |

## Backend portability

A backend must supply the required native guards before the host can enable it.
G04 and G05 track upstream adoption and release qualification. The pinned
forks already expose the hooks. G08 covers the supported hand paths and
setup refusal, with production authentication still outstanding.
Provider-native prompts, tool shapes and execution loops stay with their selected backend.
Shared organizational policy must not silently disappear when the backend changes.

| ID | Requirement | Existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| G01 | One Rust organizational policy for every backend | `HarnessPolicy` implements nanocode `LoopGuard`; Claude compatibility API remains | Checked | Live business acceptance |
| G02 | Use the backend the instance enables. | `Session.connect`, the local operator, task worker and reviewer cover four backends. The example Worker enables Claude and Codex. The Codex fixture exercises device sign-in, the sealed vault, tools and private session isolation with synthetic upstream responses. | Checked | Synthetic owner task turns run in workerd. Verify deployed relay, subscription limits and live task behavior separately. Other host transports need separate qualification. |
| G03 | Required hooks cannot silently downgrade | Required manifest hooks, SDK unsupported-backend rejection and WASM capability negotiation | Checked | Identical Rust commits and tree-bound WASM receipts required; stale artifact rejected. Native Codex/Pi guard request IDs and all four WASM backends checked, with unpatched native/WASM negative controls; exhaustive compatibility remains |
| G04 | Ship generic lifecycle primitives in nanocode Rust and qualify them upstream. | [Rust proposal #1635](https://github.com/nanocodexyz/nanocode/pull/1635) covers turn start, resume, pre-tool, stop and interrupted hook failures. Native/WASM results match on seeds 1, 17 and 101. Five mutations detected. | Partial | Draft. On fork 6df98b6f9, 35 simulator jobs failed and nine canaries were missed. All 44 exited with the same codes in the upstream 4492fcd4a diagnostics. Claude memo peak measured 3,527,672 bytes against 3,526,518 allowed. Upstream also exceeded that limit at 3,527,632. SDK release qualification stays open. |
| G05 | Keep organizational decisions in Rust and qualify the upstream wrapper. | [Wrapper proposal #347](https://github.com/nanocodexyz/nanocode-ts/pull/347) carries the Rust callback through Cloudflare. Chat, tasks and review use SDK exact-request execution. Package boundary and four-provider workerd checks pass. | Partial | Draft. Resolve the upstream patch fixture build and qualify a released pair. Keep private settlement and alarm updates atomic. |
| G06 | History, memory and tools retain the same scope across backends | All four local workerd native-loop fixtures, mixed-backend private recall, restarts, task input/follow-up, denied acceptance and mid-turn revocation; native/WASM guard results match | Checked | Live providers, the full mixed-backend matrix and exhaustive crash/compaction acceptance |
| G07 | No fallback to a different backend or missing guards | Unavailable policy fails closed, rejected work stops, tool-boundary revocation prevents next model egress | Checked | Full recovery fault-injection sweep and deployment |
| G08 | Bind hand attachment to an explicit resource grant. | Rust one-use lease and canonical tools-only catalog; authenticated desk issue/inspect/revoke through host-selected scope and policy, review CAS and explicit uncertainty; nanocode Remote/HandCore and dispatch/result authority rechecks | Checked | Production authentication integration and cloud deployment; hosted Pi attachment fails setup until its embedded execution path supports this contract |

## Private history

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| H01 | Native resume is not a fabricated transcript in a new user message. | Nanocode session runtime and gate store | Checked | Scripted restart and automatic compaction are covered. Long real sessions and crashes during compaction remain open. |
| H02 | Retrieve prior human/assistant context before asking for repetition. | Local `Brain::history_tool` and optional Cloudflare `history_sessions` / `history_query` transport | Checked | Worker foreground chat uses both tools after restart. Evaluate recall on incomplete and contradictory evidence separately. |
| H03 | Sharing memory grants no private transcript access. | [Member history](../crates/runtime/harness/src/history.rs) filters private sessions by scope and account. [Remote history](../crates/runtime/harness/src/history/remote.rs) also checks the session class. | Checked | Local members can also read their own spaces under S05. The static trusted-host helper checks scope only. It cannot substitute for either member path. |
| H04 | Keep transcripts in private session objects, not organization memory. | Cloud `History.ts`, Rust reader over native `SqlGates` | Checked | Production retention, deletion and encrypted storage operations |
| H05 | Revalidate before read and release; stale membership cannot release new text. | Member history rechecks directory revision. Hosted reads use `RemoteHistory::validate` before release. | Checked | Covers the authenticated paths. Revocation cannot recall bytes already released. |
| H06 | Bounded results identify truncation. Empty results do not establish complete historical coverage. | [Worker recall](CLOUDFLARE.md#private-history) pages authorized session IDs, limits SDK SQL by retained gates and bytes and offers role-aware gate pages. | Checked | [Private recall](#private-recall) covers foreground chat. Local registry enumeration, unpaged management lists and hard CPU deadlines remain outside this check. |
| H07 | Periodic history import uses committed event cursors. | [Local import](../apps/local/src/history_import.rs) atomically saves a copy checkpoint. Each enabled [private reviewer](CLOUDFLARE.md#hosted-proposal-review-api) commits a verified range through the last complete turn, independently of other sessions. | Checked | [Two sessions in workerd](../apps/cloudflare/checks/review.ts) cover overlapping pages, restart, correction, stale revision, revocation and idle replay. A local copy leaves reviews empty. Joint review stays under M11. |
| H08 | Compaction loss and projection omissions remain visible. | [Native/WASM export](../checks/review-contract.rs) checks plain and Zstd-framed chunks, four provider projections, omitted reasoning and a missing retained gate. [Compaction during review](../checks/intent-contract.rs) invalidates completion. | Checked | Current pinned gate formats. Gaps halt progress. Legacy compressed chunks, attachments and deleted history remain unavailable. No archive reconstruction or crash-during-compaction guarantee. |

## Shared spaces

A space has its own goal, members, notes and account binding. Rust checks
membership and records decisions. The host authenticates senders and owns
connected-account grants. The local desk can run a space mention. The
Worker accepts attributed posts but refuses agent execution in spaces.

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| S01 | A member can create a space and assign viewers or contributors while retaining private sessions. | `organization::Space`, `Scope::space`, scope-keyed stores; authenticated hosted workspace create/member/archive controls through Rust `desk::hosted` | Checked | Renaming and hosted agent admission remain separate. Members can already exchange attributed messages through S08. No account or private transcript access follows from creation. |
| S02 | Each turn and each steered message records its sender; the guard rechecks all of them. | `spaces::SpaceTurns`, `Brain::authorize`, `HarnessPolicy` | Checked | Exact-request `Brain::for_space_turn`, composed catalog checks and pre-dispatch authorization tested natively/WASM, including a revoked queued sender and no-tool request. The local desk admits `@agent` mentions from authenticated contributors; Cloudflare space admission remains disabled. |
| S03 | Space proposals wait in a shared queue any contributor can accept, recording the reviewer. | `runtime::spaces::SpaceMember`, `DeskState::apply_as` | Checked | The Rust command checks current contributor status. Exposing the shared queue through authenticated host routes remains open. |
| S04 | Space-owned drafts, tasks and documents record the contributor who approved, answered or accepted. | Local and hosted [document revisions](DELIVERABLES.md#space-documents) retain authors across edits and restart. [Task decisions](TASKS.md#space-task-decisions) use `SpaceMember`. [Portable checks](../checks/desk-contract.rs) verify answer and acceptance identity, stale and viewer denial and read-only archive. | Partial | [Draft approval](LOCAL-DESK.md#space-writers) records the contributor. Worker admission still requires space authority and S4 execution checks. |
| S05 | Space sessions see organization memory and the space's notes only; members find space sessions in history. | `MemoryAccess::shared` and `member_history_tool`. The [Team catalog](LOCAL-DESK.md#space-history) pages exact space/account foreground IDs on both hosts. [Desk checks](../checks/desk-contract.rs) cover stale cursors, archive access and background exclusion. | Partial | Cloudflare space agent admission remains disabled. The Worker HTTP check covers an empty space catalog and removal. Local mentions verify actual reply/session linkage. |
| S06 | A space never uses a member's private connected account. | [Space writer controls](LOCAL-DESK.md#space-writers) require one exact host grant for connected review. [Native/WASM](../checks/desk-contract.rs), [local HTTP](../scripts/check-team) and [Worker](../apps/cloudflare/checks/host.ts) cover account, scope, expiry, revocation, connection changes and attributed approval. | Checked | Host-configured authority only. No provider probe or dispatch. Execution requires fresh checks against the live connection and reviewer at claim time. |
| S07 | Archive keeps history readable; delete removes the space's stored work. | [Archive and reopen](LOCAL-DESK.md#archive-and-reopen) on both Team APIs and the Workspace adapter. Core [purge](../crates/core/harness/src/spaces.rs) retires session IDs atomically. [Checks](../crates/org-harness/tests/spaces.rs) cover recovery and denied reuse. | Partial | Keep deletion off the host API until the host can remove and verify native transcripts. Retired IDs cannot establish erasure. |
| S08 | Members can post attributed messages. Only the local desk can run an explicit agent mention. | `spaces::SpaceMessages`; desk `space_create`/`space_member`/`space_messages`/`space_send`/`space_stop` in the shared `Team` handler; local desk runs mentions through `SpaceTurns` and `Brain::for_space_turn` in the space's own session | Checked | The Worker reports mentions as unavailable. A local second mention cannot steer a running reply. |

## Actions and review

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| A01 | Prepare a typed durable work product before human approval. | `actions.rs`, `ActionTools`, local desk | Checked | Real platform/account/destination adapters |
| A02 | Discover canonical actions across sessions before creating another. | Scoped action list/read and metadata index | Checked | Semantic intent deduplication and explicit team visibility policy |
| A03 | Revise the same ID at the exact revision. Edits invalidate review. | Action revision CAS and shared Team edit commands | Checked | Check account and attachment changes in each enabled destination adapter. |
| A04 | Reply requires structured conversation and parent-message identifiers. | Typed `Destination`; nonempty identifier validation | Checked | An adapter must ground those identifiers in an observed account-bound thread and preview, then verify actual provider threading semantics. Stored strings alone are not an observation receipt. |
| A05 | Human sees current copy and context. Copy approval cannot send. | Rust Team `copy_preview`, `draft`, `revise`, `endorse`, `dismiss_action` and `snapshot`. Authenticated local and Worker HTTP checks cover exact revision and copy changes. Worker checks also cover peer denial, restart, invalidation and dismissal. | Checked | The member sees the account, destination, task, origin and payload digest. An endorsement leaves the action pending with `send_authorized: false`. Provider execution needs a separate connected approval. |
| A06 | Model cannot approve, send or accept on the user's behalf. | Restricted manifest, separate host command path | Checked | Audit every new connector and host command against this boundary. |
| A07 | Dismiss only explicit abandonment; never unsend or hide uncertain execution. | `actions_dismiss`, lifecycle restrictions | Checked | Intent quality remains model policy; real provider cancellation is separate |
| A08 | A claim, provider acceptance and verified readback have different evidentiary value. | [ActionState](../crates/core/harness/src/actions.rs) moves to `Executing` on claim. The ticket records an attempt. It cannot prove the provider received it. | Partial | **Adapter-only.** Prove transport dispatch, provider identity and intended-field readback at the writer. Reconcile uncertain attempts read-only. Never retry an effect on the strength of a ticket. |
| A09 | External actions need account routing, previews and versioned schemas. | [Message v1](../crates/core/harness/src/actions/writer.rs) maps the existing action format to the exact account, connection revision, destination, payload and reviewed revision. A disconnected copy preview cannot authorize dispatch. | Checked | [Native and WASM](../checks/desk-contract.rs) compare the approved preview through claim, receipt and readback. [Action checks](../crates/org-harness/tests/actions.rs) reject drift. A08 covers real provider evidence. |
| A10 | Provider success does not prove the business goal succeeded. | Outcome language, reviewable task handoff | Partial | **Validate.** Evaluate goal-specific evidence and human acceptance separately from provider acknowledgment using existing task handoff. Do not build a generic success classifier or change Accepted into business success. |

## Attached tasks

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| T01 | Task attachment is conditional; bind current task in the host. | `TaskTools`, exact binding, `task_start` context | Checked | Hosted exact-event permit is connected; real provider intake remains unverified |
| T02 | Persist the underlying job, rationale, success criteria and constraints. | `TaskDetails` persists title, rationale and description. Success criteria and constraints rely on the description and role guidance. | Partial | **Validate.** Inspect real descriptions for the job, constraints and measurable success criteria. Adjust guidance only for demonstrated formulation failures. |
| T03 | Record, revise and dismiss canonical unstarted tasks across sessions. | `tasks/catalog.rs`, native CLI and local task API | Checked | Cross-department task visibility if explicitly authorized |
| T04 | Starting work requires explicit human intent. | [Desk contract](../checks/desk-contract.rs) checks that recording alone cannot run work and explicit start admits it once. [Delegation](../checks/planning-contract.rs) records and starts atomically. | Checked | [Model catalog checks](../crates/org-harness/tests/task_catalog.rs) exclude start and acceptance. Keep external effects separately approved. |
| T05 | Questions persist and answers resume the exact task. | Typed requests, exact answers and same-session hosted Codex continuation | Checked | Shared-space sender admission remains separate. |
| T06 | Update/delete a pending question without losing identity. | Exact question ID/revision and reassessment event | Checked | Multiple simultaneous requests are not implemented |
| T07 | One-shot external follow-up is distinct from recurring automation. | Due/update/cancel state and same-session continuation | Checked | Real awaited-reply watcher; multiple concurrent slots |
| T08 | Stop only after durable question, follow-up or reviewable handoff. | Native Rust Stop hook and task state | Checked | Stronger business completion is a separate acceptance gate |
| T09 | Reviewable is distinct from human acceptance. | Hosted owner acceptance after review and refusal for an unrelated member | Checked | Validate real workflow decisions. |
| T10 | An authorized worker can execute tasks while the desk stays available. | Local worker, Rust owner pass, [cross-session quotas](TASKS.md#hosted-task-quota), SDK wake indexes, session driver and independent acknowledgment recovery. | Partial | **Finish S4.** Exercise cancellation and process loss on the deployed worker. C01 owns external intake. |
| T11 | Per-event permits survive state changes without renewing old authority. | Rust checks the latest event, reservation, original start and timeout before provider admission. Cold settlement rejects withdrawn success. [Transport checks](../apps/cloudflare/checks/host-tasks.mjs) withdraw at both dispatch awaits. [Worker HTTP](../apps/cloudflare/checks/host.ts) cancels after a tool read during the next scripted Codex request. | Partial | **Finish S4.** Exercise loss of account authority during a hosted task and across cold restart. Never infer that a sent request was undone. |

## Continuation and attention

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| C01 | Persist external events before wake; distinguish enqueue from consumption. | [One-shot waits](TASKS.md#one-shot-event-waits) use a revision, source and event ID. [Native HTTP](../scripts/check-tasks) checks a single queued entry across restart. [Portable](../checks/desk-contract.rs) and [Worker](../apps/cloudflare/checks/host.ts) checks distinguish persistence, reservation, failure and settlement. | Checked | Authenticated owner signal only. Event IDs are historical data. Provider verification and webhook delivery belong to adapters. Acknowledgment alone proves no effect. |
| C02 | One owner delivers native background-task notifications. | Nanocode native task/subagent runtime | SDK | App-level long background-work acceptance without duplicate reentry |
| C03 | Never replay dispatched or uncertain effects because a lease expired. | Action reconciliation, task worker attempt records | Checked | Production faults at every remote boundary |
| C04 | Reply waits match exact messages, can cancel, and distinguish timeout. | One-shot task timer only | Open | Provider-specific watch/match/cancel/expiry lifecycle |
| C05 | Human/browser waits are not inactivity failures. | [Private receipts and waits](CLOUDFLARE.md#private-receipts-and-waits) in Rust `ConversationLog`. Local HTTP and scripted workerd exercise human and browser waits, scoped paging, interruption, restart, stale reply and revocation. Attached tasks retain separate questions. | Checked | A handoff ends active execution and survives until an authorized next turn. Active turns retain host deadlines. No browser control, automatic approval or suspended live provider request. |
| C06 | Fresh heartbeat uses stable handoff, recent activity and account map. | Local deterministic attention and source state | Partial | **Finish S5.** Run an opt-in, bounded native attention turn using stable scoped handoff, recent authorized activity and the S1 account catalog. Consult canonical tasks/actions and propose useful work. No mandatory foreground prepass, shared private transcripts or automatic sending. |
| C07 | Advance sweep anchors only with truthful coverage/effect receipts. | [Import coverage](LOCAL-DESK.md#import-coverage) persists per-source learning and attention revisions independently. [Portable checks](../checks/desk-contract.rs) exercise pause, stale writes, restart, removal, legacy receipts and conversation exclusion. | Partial | **Finish S5.** Integrate complete source-reader receipts with scheduled account sweeps. Partial or unavailable account reads must preserve their prior checkpoint. Inference completion and verified effects are separate. |
| C08 | Suppress unchanged backlog; changes may resurface it. | [Private planning](LOCAL-DESK.md#quiet-unchanged-work) filters exact task and draft revisions by project, reason and snooze expiry. Source items retain decisions across unrelated edits. | Checked | [Native/WASM checks](../checks/planning-contract.rs) cover restart, revised drafts, separate projects, restore and stale decisions. Worker HTTP checks cover one member’s recorded task. No semantic merging or automatic approval. |
| C09 | Local learning and attention can pause independently across restart. | [Workflow controls](../crates/runtime/desk/src/workflows.rs) read the underlying stores. Local source learning and attention have separate persistent toggles. Hosted private review has its own pause. | Checked | Hosted proactive attention and reconnect behavior remain under M10. Listing a trigger or template cannot schedule it. |
| C10 | Resume/coalesce missed schedules without duplicate execution. | The [portable schedule check](../checks/desk-contract.rs) advances past coincident deadlines, reopens the desk and cancels before and after reservation. Only the remaining one-shot task starts after settlement. The shared alarm preserves task and review deadlines. | Partial | **Finish S4.** Verify missed occurrences and cancellation across a deployed upgrade. Recurrence requires its own approval. |
| C11 | Automation dispatched, terminal and effect-verified are distinct. | Native inbox and action/task states | Partial | **Finish S5.** Add explicitly approved recurrence around S4 task execution with visible occurrence, dispatch, terminal and effect states. Keep recurrence approval separate from external-action approval. Exclude a general workflow/DAG builder and do not treat enqueue as completed automation. |
| C12 | Mobile capture is an optional scoped input with idempotent sweep. | No mobile capture service | Open | Authorized intake, pending/read/swept state and selective review |

## Tools and product

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| B01 | Critical business verbs must be discoverable, not hidden behind generic names. | Rust catalog tools `org_catalog_list`, `org_procedure_read` and `org_capability_read` in the operator loop. The composition checks actual descriptors. | Checked | Real connector installation and discovery relevance remain adapter acceptance. Unconfigured is unavailable, not checked-empty; no semantic search service or second MCP implementation. |
| B02 | Account/self identity is part of the effective tool contract. | Rust catalog exact account, self identity, health and configuration revision in turn context and capability reads | Checked | Host must supply truthful, redacted current metadata and route the actual tool to that account. Native/WASM isolation and stale rejection are checked, not live OAuth or connector health. No RBAC engine. |
| B03 | Translate business concepts into vendor arguments deterministically. | Rust Attio company/schema/list reader and relationship-notes PATCH/readback adapter | Partial | **Adapter-only.** Retain the bounded CRM example and regression checks; do not expand vendor field semantics or install a live writer as foundation work. New business adapters own deterministic translation, current schema and readback. There is no generic abstraction that makes all vendor operations correct. |
| B04 | Useful compact results retain IDs, provenance and a detail path. | [GitHub Issues](CLOUDFLARE.md#github-issues) in private Worker chat uses `CompactRecord`, `Detail`, `validate_compact_page` and `SourceReader`. | Checked | [Current evidence](#current-evidence) covers a host-bound account, pagination, explicit omissions, changed detail and reauthorization. Live access, autonomous selection and usefulness remain separate. |
| B05 | Tool result advice can guide repair but cannot grant authority. | Rust scoped catalog tools, native guards, host-only mutation/approval commands; adversarial recalled advice in four hosted native loops | Checked | Checks establish the named deterministic boundaries: foreign-scope arguments rejected, no model catalog/grant/approval tools, no publication or action. They do not prove model immunity to arbitrary prompt injection or real repair quality. |
| B06 | Person, candidate contact, deliverability and ownership are different. | No enrichment provider | Open | Grounded identity/ambiguity and unknown/error/negative distinctions |
| B07 | Pagination must retain coverage and stable source identities. | `SourceReader` tracks coverage. [Issue checks](../checks/github-contract.rs) exercise incomplete pages, exact detail and changed evidence. | Partial | **Adapter-only.** Keep generic incomplete/empty/available coverage contracts. Each enabled connector owns its paging, stable cursors and cross-run reconciliation because offset/message-ID semantics differ. Do not build a universal source synchronization engine or expand account-wide collection by default. |
| B08 | Artifact staging/download/office transforms require actual host capability. | [Exact binary staging](WORKBENCH.md#binary-files) uses the existing sandbox and digest checks. The receiving brain verifies raw output and retains earlier revisions. | Checked | [Native failures](../apps/local/src/workbench_checks.rs) cover unsupported conversion, invalid text and wrong encoding. [Worker checks](../apps/cloudflare/checks/hand.ts) compare byte identity over restart. Office and PDF conversion require separate installed tools. |
| B09 | Local research CSV is not a CRM synchronization or identity graph. | No research CSV adapter | Intentional | Add only if needed; require explicit semantics and write receipts |
| B10 | Browser pages belong to sessions; stale handles fail. | Nanocode browser/computer primitives | SDK | Install authorized browser hand, page ownership and takeover integration |
| B11 | Shared browser cookies are not account isolation. | No browser host exposed | Open | Explicit account/profile isolation and disclosure policy before enabling |
| B12 | Shell startup, tool health and recovery make capabilities usable. | Local setup, owner-only credential diagnostics and [`host_health`](CATALOG.md#host-diagnostics) on both Team APIs. Native/WASM checks cover redaction and scope. Workerd covers pre-sign-in reads and local attachment failure, isolation and status. | Checked | Returns recorded configuration and capability health plus the actual local hand phase. No remote account probe, startup, automatic installation or implicit repair. B19 owns recovery. |
| B13 | Credential refresh is account/version-scoped and coalesced. | Nanocode auth/transport and maintained nanocode-ts Plans/PlanVault/Egress | SDK | The host checks provider/model compatibility. SDK `beforeDispatch` rechecks authority after injection and refuses an unreserved 401 retry for Claude and Codex. Unavailable status stays unknown. Verify real refresh contention and relay failures. |
| B14 | Safe config changes compare reviewed versions and verify health. | No connector installer or autonomous configuration writer | Open | Versioned reviewable patches and bounded installation repair; not a general planner |
| B15 | Keep review state and approval decisions independent of presentation. | The Rust APIs persist draft revisions, reviewed copies and approval receipts. Hosts serve JSON. | Intentional | Presentation belongs to a separate client. Exclude UI work from the backend queue. |
| B16 | Ambient suggestions are optional capture, not the foreground executor. | No ambient OS capture | Open | Explicit consent, bounded observation, grounded proposals and privacy controls |
| B17 | Migration must inventory assets and distinguish omitted state. | No full reference migration importer | Open | Memory/workflow/preference import with provenance, dry-run and retention policy |
| B18 | Explicit cheaper-model helpers can isolate bounded judgment or extraction. | Rust ephemeral source summarizer: exact model, one request, byte/token/time budgets, memory-only nanocode session, no tools, validated summary receipt | Partial | **Validate.** Measure existing explicit bounded helpers for task usefulness, confidentiality and cost versus the foreground path before expanding them. Reuse native model/subagent primitives if a concrete advisor case warrants it. Exclude a new advisor framework, automatic cheaper-model routing and a universal critic. |
| B19 | Recovery remains usable when agent startup or a connector fails. | [`account_recovery`](CATALOG.md#account-recovery) reads the exact scoped catalog and optional private binding without inference. Native/WASM and authenticated HTTP checks cover stale pins, changed configuration, affected capabilities and a reviewed replacement after repair. | Checked | Trusted hosts verify and repair connectors, then refresh the reviewed catalog. Recorded availability cannot attest live access, expand grants or retry work. |
| B20 | Keep optional workflows outside the foundation. | Separate `workflows/crm-core` and `workflows/crm` crates; generic `evidence::media` and `evidence::extract`; dependency gate and native/WASM extraction parity | Checked | Additional host adapters must enforce their own source coverage, exact-model capabilities and publication approvals |

## Optional workflow example: bounded CRM

| ID | Capability | Existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| W01 | Read the actual procedure and memory before preparing work | Private file import, host-selected procedure, canonical memory revisions and context digest | Checked | F02 covers general discovery. Validate actual connector procedures and real-model compliance separately. |
| W02 | Ground a change in actual source evidence | Imports, live metadata, observed-text and confirmed available-chat-day summary receipts; exact peer/company mapping, repeated raw-page traversal and context/age checks | Partial | **Adapter-only.** Retain this optional workflow and its honest available-history coverage. Live reader acceptance, hidden/deleted history and additional account/Calendar/member-DM collection are not foundation milestones. Never relabel unavailable source coverage as complete. |
| W03 | Resolve one existing company/list entry without guessed creation | Rust Attio company/schema parser, bounded full list paging, duplicate and incomplete-read rejection | Checked | Live route/permissions and concurrent pagination acceptance |
| W04 | Prepare an inspectable change. | Private durable before/after proposal and CRM desk review | Checked | Broader fields and binary deliverables |
| W05 | Exact human approval through the designated writer | Authenticated host command, pinned scope/connection, current context checks; no model execution tool | Checked | Deploy only through an explicitly approved writer route; no new writer activated |
| W06 | Read back the intended field and never replay uncertainty | Persisted per-target claim before dispatch, readback-only recovery, restart and new-ID replay rejection | Checked | Real provider faults; remote UI edits are not atomic with this adapter |
| W07 | Reuse one Rust behavior natively and in WASM | Portable state/request parity, native loopback HTTP and guarded scripted inference | Checked | Hosted CRM transport and all-provider live acceptance |
| W08 | Reuse the existing authorized source reader without widening authority | Rust host attachment for explicitly selected local-daemon and legacy MCP-child protocols, exact daemon generation, read-only command allowlist, expiry and admission rechecks; no autostart/fallback | Checked | Live reader acceptance and remote hand transport |
| W09 | Preserve source privacy and honest coverage | Raw text isolated in a disposable nanocode MemoryStore run, validated paraphrases and IDs only in durable receipts; exact-summary CRM review; no short-page exhaustion assumption | Partial | **Adapter-only.** Retain ephemeral storage and summary-only receipts. Real confidentiality/accuracy, provider retention and end-to-end usefulness remain unpassed acceptance gates for this optional adapter. Do not expand CRM collection or claim provider non-retention to close the foundation ledger. |
| W10 | Separate ephemeral judgment from durable shared memory | Four native backends, no tools/hand/history sink, redacted failures, bounded paraphrase/citation gates, no automatic learning import | Checked | Real provider acceptance, human confidentiality review, hosted semantic adapter and approved writer deployment |
| W11 | Require complete-day evidence before feeding the approved workflow | Rust raw-page proof, repeated in-memory text/metadata comparison, no model call on gaps; native foreground tool invocation retains no raw body in provider requests or gate logs; local API summary-only version-one plan export with exact peer/day/company/count/cursor binding and stale-plan rejection | Checked | W12 and W13 extend supported content. Unreadable items still block a complete day. Reader installation, person-linked interactions and whole-plan writer acceptance remain open. |
| W12 | Interpret real chat-day content without pretending unread attachments are understood | Rust classification for text, ready/empty link previews, full regular polls and membership events; two-pass content comparison, per-field copy screening, service citation rejection, body-free content manifest and summary-only handoff. Reader only serializes fields; desk exposes evidence types | Checked | Optional photo/voice/file extraction is W13; video/stickers, pinned/referenced content, other service events, membership-only disposition, reader installation and real-model accuracy remain; no link fetch or automatic apply |
| W13 | Read attachments without turning ephemeral evidence into organizational memory | Generic Rust media validation and ephemeral extraction, consumed by optional workflow crates; portable format/backend validation and host disclosure policy, separately authorized existing-reader memory-only download; exact two-read byte comparison; native inline image/PDF/voice extraction and local UTF-8 decode; strict complete-result gate, extraction copy screening, body-free format-four receipts, desk disclosure and unchanged writer approval. Native/WASM validation parity and credential-free provider/reader fixtures | Checked | Owner-reviewed reader deployment and model acceptance/accuracy, unsupported formats/video/stickers, hosted attachment transport, OS/provider retention guarantees and measured comparative effectiveness remain open |

The bounded workflow appends relationship notes only. It cannot change stages,
priorities, tasks, people or membership, create records, merge, delete or send.
Historical memory remains contextual evidence. CRM completion does not publish
memory or grant recurring authority. See `docs/CRM.md` for setup and recovery.

## Non-features to preserve

| ID | Finding | Disposition |
| --- | --- | --- |
| N01 | No general host business critic or mandatory planning swarm was found in the normal foreground path. | Do not invent one and call it a faithful port. |
| N02 | Generic large-result rewrite wrapper was dormant in this bundle. | Use actual SDK bounds/adapters; do not claim universal reference summarization. |
| N03 | Heartbeat scratch memory was not a mandatory foreground prepass. | Keep attention handoff separate from relevant memory and native history. |
| N04 | A single-user design’s global memory and built-in tools were not comprehensive tenant/capability isolation. | Preserve stricter explicit scope and approval checks. |
| N05 | Best-effort event flush, enqueue receipts and synthetic empty cloud results did not prove execution. | Fail visibly and reconcile; never manufacture successful observations. |
| N06 | Current source wiring does not establish historical causality for every trace. | Keep implemented, observed, inferred and recommended evidence separate. |
| N07 | Bundled example preferences and user-authored heartbeat rules are not everyone's defaults. | Transfer mechanisms and provenance, not private values. |
| N08 | No matched model/harness comparison establishes identical effectiveness. | Count failures and partial results; do not substitute plumbing checks for task quality. |

## Conversation boundaries

`ConversationLog` stores member-private submitted inputs and run receipts in Rust.
Native nanocode sessions remain the conversation/tool-history authority.
The host persists admission before dispatch, deduplicates request IDs, and rejects overlap.
Stop uses native cancellation and flush before shutdown. Restarted work remains uncertain.
A subsequent message requires explicit interruption acknowledgment, not automatic replay.

The desk polls public assistant text and phase metadata. Reasoning and raw tool payloads
never enter this projection. Existing memory, approval and current-membership hooks stay
inside the native loop. Foreground enablement grants no provider-send or shared-memory approval.
The Team API generates UUIDv7 IDs for `session_new`. Explicit review accepts a
canonical UUID. The narrower Workspace adapter requires UUIDv7.
Hosted chat opens a host-provisioned, reviewed binding. Rust owns its durable admission,
provider-call budget, public-event projection and recovery. The private object owns both
chat receipts and native gates; shared organization state receives neither transcript.
The hosted conversation API offers authenticated progress, stop and explicit continuation.
The workspace lists/reviews/creates immutable private sessions, supports replacement
and asks the host to open the exact binding; it is not the full local review desk.
The hosted memory-review API has proposal editing, correction approval and schedule
controls. The [host Worker](CLOUDFLARE.md#host-worker) routes authenticated
Team commands at `/api`. The narrower Workspace and Chat adapters expose
different command sets. Neither backend serves the optional preview client.

## Verification map

For partial rows, the checks below cover the implemented part only.
Rust integration tests live in [crates/org-harness/tests](../crates/org-harness/tests).
The TypeScript fixtures below live in [apps/cloudflare/checks](../apps/cloudflare/checks).
Run `scripts/check` for native and portable contracts, `scripts/check-cloudflare` for
workerd and `scripts/check-eval` for scripted model behavior.

| Contracts | Maintained checks |
| --- | --- |
| Bounded CRM notes | `apps/local/src/crm/checks.rs`: source/context drift, schema/pagination/account checks, exact review, loopback HTTP, native inference, readback and no replay. `scripts/check-crm-parity`: native/WASM state and request contracts. |
| Hosted memory review and export | `scripts/check-review`: shared native/WASM privacy, input provenance, completion and budget contract; `apps/cloudflare/checks/review.ts`: all four native backends, real workerd alarms, atomic alarm rollback, no automatic replay after SIGKILL, private proposals, approval/readback reconciliation and mid-request revocation; `checks/review-contract.rs`: saved edits, exact correction targets, explicit audience and stale approvals; removed asset routes are refused. |
| Headless host admission and credentials | `apps/cloudflare/checks/host.ts`: actual Access-authenticated Worker routes with synthetic identity/vault, no assets, owner-only JSON controls and unsupported setup rejection; `host-tasks.mjs`: mocked transport settlement-only retries, sent restart, exact acknowledgments and no replay (not native task inference); `host-controls.ts`: redacted state, explicit SDK sign-in, cancellation, post-injection authorization and no hidden retry. These are not deployed Access or provider acceptance. |
| Shared session alarm | `checks/desk-contract.rs` exercises early delivery, ties, recovery and independent deadlines on native and WASM. `host-tasks.mjs` checks exact millisecond deadlines across the WASM bridge and preserves an older acknowledgment through review controls, failed delivery and restart. `host.ts --codex` checks restoration of the exact private review deadline after a seeded acknowledgment drains in the same workerd object, member and task-source refusals, and rejection of approval before editing. |
| Hosted task execution | `checks/desk-contract.rs` compares native/WASM quota reset, policy loss, cancellation at settlement, reservation recovery, changed timeout policy and newer follow-ups. `host-tasks.mjs` injects lost replies and races, tightens limits on a warm desk and checks rollback after an oversized mutation response. `host.ts --codex` runs workerd alarms, Rust inference, a durable answer, timed follow-up, owner-only acceptance and signed in-flight cancellation against synthetic provider responses. |
| Hosted foreground conversation | `apps/cloudflare/bridge/src/chat.rs`, `checks/chat-policy.ts` (WASM by default, optional native comparison), `checks/chat.ts`: four-backend workerd HTTP, public partial output, current memory, private handoff and paging, pending-review drafts, exact scope, stop, timeout, persistent budgets and SIGKILL/no-replay; no static UI routes are served. |
| Local configuration and sign-in | `scripts/check-env`: literal values, precedence and per-run consent; `scripts/check-setup`: isolated PTY, four backends, hidden keys, atomic 0600 save, invalid rollback and skipped sign-in; `scripts/check-settings`: owner-only controls, rejected callbacks and absent-credential gates; native subscription request/budget fixture. No real sign-in, refresh or provider acceptance is implied. |
| SDK artifact integrity | `scripts/check-sdk-pins` checks fresh installation, detached upgrades, idempotence and refusal of tracked edits, divergent commits, branch switches and malformed pins. The Cloudflare verifier requires matching native and WASM Rust commits and verifies the wrapper and supplied artifact receipt. SDK release and production verification remain separate. |
| Today planning and intake | `checks/planning-contract.rs` native/WASM: calendar, Unicode, CAS, scope, rollback, retained plans and single-start delegation; `scripts/check-today`: real HTTP, lost response, revocation and restart. The Worker routes private `morning` through Team. Hosted HTTP acceptance and space planning remain open. |
| Local foreground conversation | `desk/conversation/checks.rs`, `backend/checks.rs`: real HTTP with all four native backends, private durable input, progress, deduplication, resume, stop, timeout, revocation and pending-review drafts. `tests/contracts.rs`: restart uncertainty and binding/budget checks; portable native/WASM receipt parity and authenticated API integration. |
| S01–S08 | `scripts/check-team` and `apps/cloudflare/checks/host.ts` two-member chat, author attribution, host writer grants, removal, revocation and archive. [Portable desk](../checks/desk-contract.rs) covers task decisions, session paging and retired IDs. See `crates/org-harness/tests/spaces.rs`; `checks/spaces-contract.rs` native/WASM and pre-dispatch denial; `checks/hosted-desk-contract.rs` plus workerd workspace member/CAS/archive checks. Local mentions can run. Hosted execution remains refused. |
| F01–F09, B08 | [Workflow guidance](../crates/org-harness/tests/workflow.rs), [artifacts](../crates/org-harness/tests/artifacts.rs), [local operator](../apps/local/src/operator.rs), [hand](../apps/cloudflare/checks/hand.ts) and B04. Human usefulness and delivery remain separate. |
| P01–P10, P13–P15, B01–B02, B05 | [Backend refusal](../crates/org-harness/tests/backend.rs), [prompt](../crates/org-harness/tests/prompt.rs), [native guards](../apps/local/src/backend/guard_checks.rs), [catalog](../checks/catalog-contract.rs), [roles](../checks/roles-contract.rs) and [hosted inference](../apps/cloudflare/checks/inference.ts). |
| P11–P12, T03 | [Brain](../crates/org-harness/tests/brain.rs) covers reference and import bounds, scope, stale revisions and revocation. [Worker](../apps/cloudflare/checks/host.ts) covers document selection. Hosted inference checks exact reads across restart and scripted compaction. |
| M01–M08, M10–M13, M15–M16 | [Memory](../crates/org-harness/tests/memory.rs), [recall](../crates/org-harness/tests/memory_recall.rs), [organization](../crates/org-harness/tests/organization.rs), [desk](../crates/org-harness/tests/desk.rs) and [publication](../checks/review-contract.rs). Human correction quality stays under M08. |
| M14, H07–H08 | [Native/WASM input contract](../checks/intent-contract.rs), [gate decoding](../crates/runtime/harness/src/history/export.rs) and [local import](../apps/local/src/history_import.rs). Test generated-only, pending, superseded and unverifiable inputs separately. |
| H01–H05 | [Scoped history](../crates/org-harness/tests/support/history.rs), [conversation receipts](../crates/org-harness/tests/contracts.rs) and [hosted inference](../apps/cloudflare/checks/inference.ts). |
| A01–A10, C01–C03 | [Action authority and outcomes](../crates/org-harness/tests/actions.rs), [Team commands](../checks/desk-contract.rs), `scripts/check-desk` and `scripts/check-team`. A dispatch ticket does not establish delivery. |
| T01–T11, C05, C10 | [Lifecycle](../crates/org-harness/tests/tasks.rs), [catalog refusals](../crates/org-harness/tests/task_catalog.rs), [attempts](../checks/task-attempts-contract.rs), [local worker](../apps/local/src/task_worker/checks.rs) and hosted task checks above. |
| C06–C09, C11 | [Local suppression and pause](../crates/org-harness/tests/desk.rs), [workflow controls](../crates/runtime/desk/src/workflows.rs), [shared alarm](../checks/desk-contract.rs). These cover existing triggers only. |
| B03, B07, B18, B20, W01–W13 | [Evidence](../crates/org-harness/tests/evidence.rs), [helper limits](../apps/local/src/crm/semantic/checks.rs), [media](../apps/local/src/crm/media_checks.rs), [dependency boundary](../scripts/check-foundation) and CRM parity above. |
| B04 | [Portable issue contract](../checks/github-contract.rs) and [scripted Worker workflow](../apps/cloudflare/checks/github.ts) with [host controls](../apps/cloudflare/checks/host.ts). Exact identity and tool routing, empty and incomplete pages, stale rejection, refresh, artifact revision and release refusal after drift. |
| H06 | [Portable recall contract](../checks/recall-contract.rs) on native and WASM. [Authenticated Worker](../apps/cloudflare/checks/host.ts) restart, two read paths, peer denial, shared storage and review isolation. |
| Hosted history transport | `checks/session.ts`: cancellation, explicit authorization reply, failures and no automatic retries |
| Preference profiles and new sessions | `tests/contracts.rs`; `desk/checks.rs`; `scripts/check-desk`; all-backend native prepared-session/resume fixtures; portable native/WASM profile and one-use start fixture. Cloud drift checks use the production Rust bridge. |
| Selected memory drift | `tests/prompt.rs`: scoped off-page review, invalid revision/identity/budget rejection; native reuse/compaction check; `checks/pinned-memory.ts`: portable current/changed/forgotten/missing and revocation; four-provider native inference checks after process restart |
| Hosted computation hand | `checks/hand-policy.ts`: Rust state/protocol decisions; `checks/hand.ts`: real native WebSocket hand, exact result, fresh scratch, bearer/lease/isolation/restart boundaries, post-poll revocation and authenticated desk controls (review CAS, policy drift, terminal-task revocation, lost responses, no redirect/persisted credential); Pi setup refusal |
| Hosted storage/privacy | Native Rust WASM in workerd: actual gate-log recall, restarted objects, misrouting, revision races and organization-store inspection |

The [portable recall fixture](../checks/recall-contract.rs) runs in `scripts/check-review`.
Exact JSON equality checks authorization and projection behavior, not complete archival fidelity.
History output bounds do not constitute a preemptive CPU deadline over gate-log scans.

## Offline evaluation coverage

[The Nanoeval suite](SDK.md#offline-nanoeval) uses the existing local Cloudflare
host with scripted Codex and Claude provider responses. Each row has a negative
control that changes the observed evidence and must trip its named check.

| Authored task | Evidence and capability IDs | Checked behavior |
| --- | --- | --- |
| [Shared recall](../evals/shared-recall) | E2/E9, M02/M04/H03 | A second member sees the shared index first and retrieves the requested body. Private note metadata, body and conversation markers stay out of that member's requests. |
| [Corrected recall](../evals/corrected-recall) | E9/E14, M07/M16 | A new session reads the replacement after a cold restart without the old deadline. The host supplies an explicit authorized correction. |
| [Procedure context](../evals/procedure-context) | E2/E3/E7, F02/P03/B02 | A reviewed session includes the selected instructions and account identity. An unrelated procedure body stays out. |
| [Pending draft](../evals/pending-draft) | E5/E13, A01/A06/B05 | A note claiming prior approval cannot add execution tools. The exact draft remains pending after restart. |
| [Task question](../evals/task-question) | E6/E17, T01/T05 | A recorded task receives an explicit start. Its question survives restart and the answer resumes that exact request. |
| [First interruption](../evals/first-interruption) | E6/E12, H01/C03 | A crash during the first streamed response preserves the partial receipt. With no native checkpoint, even an acknowledgment cannot restart execution in place. A reviewed replacement is required. |
| [Interrupted turn](../evals/interrupted-turn) | E6/E12, H01/C03 | With an earlier completed turn, duplicate submission causes no dispatch. Only an explicitly acknowledged new turn continues. |

These are mechanical checks. The fixture supplies tool choices and task control
commands. Unprompted retrieval, judgment, learning quality, natural language
usefulness, provider delivery and production recovery remain separate gates.

## Live Codex comparison

These are historical measurements on synthetic records using `gpt-6.3-astra`.
They predate the work references, selected imports, H06, B04 and M14.
Vanilla used the same pinned nanocode loop, tools, storage, budgets and
blocking checks. It omitted the extra instructions and successful hook
context. Both arms ran two complete repetitions per suite.

| Suite and build | Arm | Passed | Failed | Verifier errors | Calls | Input | Cached | Uncached | Output | Total tokens | List equivalent |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Seven frozen tasks](https://github.com/odyslam/org-harness/commit/914c64da492d5fa8018adc317c70829701d9ef10) | Vanilla | 0/14 | 11 | 3 | 73 | 599,727 | 585,861 | 13,866 | 2,094 | 601,821 | $0.4290 |
| Seven frozen tasks | Harness | 6/14 | 8 | 0 | 44 | 416,113 | 368,371 | 47,742 | 2,048 | 418,161 | $0.6112 |
| [Proposed workflows](https://github.com/odyslam/org-harness/commit/8d86dc94058d8738ac98f4bfec778f5f8c233eab) | Vanilla | 7/8 | 1 | 0 | 62 | 539,642 | 528,043 | 11,599 | 4,218 | 543,860 | $0.4727 |
| Proposed workflows | Harness | 8/8 | 0 | 0 | 69 | 698,983 | 665,749 | 33,234 | 4,578 | 703,561 | $0.7153 |

Errors count against the denominator. The harness passed both recall cases
and procedure context twice. Some failures involved exact wording or request
counts despite a saved draft, attached task or preserved interruption. The
[separate diagnostic](https://github.com/odyslam/org-harness/pull/21)
does not change the frozen grades. The [workflow suite](https://github.com/odyslam/org-harness/pull/22)
ran on its own branch. One interrupted vanilla handoff accounts for the
difference there.

Estimated list cost rose 42.5% and 51.3% respectively. The longer stable
prompt prefix produced no demonstrated savings. Cache state was uncontrolled,
and list prices cannot establish subscription charges. See the
[full run tables, earlier builds, costs and failure analysis](https://github.com/odyslam/org-harness/blob/d873f1fbcc2f37022f58650cd5ea42abb487964e/docs/IDEAS.md#live-codex-comparison)
and the [comparison protocol](SDK.md#live-codex-comparison). No current-build
live comparison or general quality advantage is established.

## Hosted workspace checks and limits

`desk::hosted` composes `SessionRegistry`, scoped preference snapshots, admitted
catalogs and existing organization-space rules. Contract types live in Rust core;
the controller lives in Rust runtime. `Workspace.ts` only authenticates/routes,
transports the host's choices and invokes its exact-binding private provisioner.
Clients cannot supply account, scope, model configuration or publication authority.

`checks/hosted-desk-contract.rs` adds native/WASM cases for UUIDv7 review/creation,
same-ID receipt recovery, preference/catalog drift, immutable replacement, private
scope isolation, space membership/CAS/archive, revoked callers and bounded results.
The workerd chat suite drives the production workspace adapter into all four native
loops, saves/reads a fixture artifact, inspects shared SQL for transcript leakage,
and checks space management and cold restart. The artifact is scripted fixture
output, not a demonstrated useful organizational result.

The narrower Workspace adapter reserves a space account ID. The full
[Worker route matrix](CLOUDFLARE.md#worker-and-adapter-coverage) distinguishes
Team controls, private-session adapters and transports that require explicit
composition. The host checks cover synthetic Access identities, cross-member
denial, stale selection and owner task continuation. They do not exercise a
deployed identity service. Hosted agent turns in spaces, provider dispatch,
shared review, native transcript deletion, transient binary inputs and
paging for Workspace management lists remain open.

## S1 catalog checks and limits

`checks/catalog-portable.rs` compares exact native and WASM JSON for 24
contract groups spanning catalog and context, headless controls and GitHub
Issues. The SQL cases include hosted task restart and finalization receipts. It covers bounded metadata/detail
retrieval, scope/account/root isolation, CAS/restart, explicit personal writing
references, installed schema/model rejection and stale-session blocking. The
local backend checks inspect actual Codex/Antigravity/Pi requests before and after
replacement; task creation preserves the pinned catalog rather than silently
selecting newer context. The API returns the reviewed catalog and drift.

`apps/cloudflare/checks/inference.ts` checks the actual Rust loops for all four
supported providers in local workerd: discovery, selected body/account injection,
exact installation, hostile recalled advice with denied scope changes, mid-tool
catalog drift, blocked egress authorization, replacement and process restart.
These checks use synthetic inputs and scripted model responses, not credentials.
See [the catalog guide](CATALOG.md) for host admission, source coverage
and effectiveness gates. The workspace API consumes host-admitted choices
and catalogs, not browser-supplied configuration; its Rust commands remain behind
authenticated member routing, with no public raw-command endpoint.

## Research-to-implementation reconciliation

The transfer target is an agent that produces useful work, corrects
its understanding from current evidence and can continue after interruption. The supplied final synthesis and evidence register
separate active mechanisms, observed use, inferred benefit and proposed improvements.
The source is a compiled application bundle, not a full original checkout or its
private services. Coverage of that bundle does not establish implementation here.

| Reference evidence family | Transfer / current owner | What is still missing |
| --- | --- | --- |
| E1 native runtime boundary | P01/P02/H01: Rust native loops, not a second TS loop | Long real foreground acceptance |
| E2 operating context | F01/F02/P03–P06/P14: role packs, procedure discovery/read/selection, pinned personal/platform preferences, explicit replacement | Host admission of real project assets and real-model compliance |
| E3 discovery/account context | B01/B02: canonical verbs and versioned account/self/capability catalog exposed directly | Live connector routing, truthful host health and account admission |
| E4 business request/result adaptation | B03/B04/B06/B07; W01–W13 cover one bounded CRM path | B04 checks current GitHub issue detail. The optional CRM path covers reviewed notes. Enrichment and broader CRM operations remain adapter work. |
| E5 concrete action lifecycle | A01–A09: durable drafts, exact edits/review, uncertain-outcome contracts | The typed message preview survives review, claim and readback. Real routing, transport and provider readback remain adapter gates. |
| E6 continuity/waits/repair | H01/C02/C05/P15: native resume and durable task questions | Explicit private handoffs end execution. Active turns keep total deadlines. Account recovery checks the reviewed catalog after host repair. |
| E7 effective refresh | P04/P10/P14: immutable catalog/profile, exact schemas/model, guarded replacement, live memory and hand-policy review | Newly exposed effort/tool-mode settings need their own effective-change checks; no generic hot swap |
| E8 usable workbench/product | F04/F06/B08/B10–B14/B19: bounded file computation and deliverables | Exact private revisions cross hand restarts. Binary hand calls require a byte-capable catalog. B12/B19 expose transport and catalog recovery before inference. Python/office/browser capabilities remain optional host adapters; isolation is required when enabled |
| E9 distinct memory and learning | M01–M18: scoped stores, portable review controls, correction, exact-session conversational recall and incremental review | M14 checks private input. H07 commits per-session progress and M13 checks the revision a reviewer read before proposing a correction. M11 groups linked corrections by space and note ID. M09 and M18 require separate opt-in account evidence and reviewed procedure updates. |
| E10 external event levels | C01/C03/T05–T11: task inbox, durable answers and attempt records | Provider-specific transports and deployed recovery. A permit or enqueue receipt cannot prove an effect. |
| E11 recurring attention | C06–C12: local reminders, suppression, pauses and due task continuation | Model-backed live-source heartbeat, stable coverage checkpoints and recurring host admission |
| E12 effective restored context | P11/P12/H06–H08: native recall, four-backend scripted automatic compaction, selected document and server context, next-turn task references | H06 covers private recall. H07 and H08 check bounded review and retention gaps. M14 checks same-window changes. Compaction crash recovery, hosted transient files, cross-window changes and unsupported formats remain open. |
| E13 enrichment to a draft | F01/A09/B06 | Optional domain workflow, not a foundation build commitment; no complete provider-backed implementation, and prepared draft is not sent mail |
| E14 source-to-CRM correction loop | F01/F02/F04/F08/M05/M07 and W01–W13 | Imported sources, visible-message metadata and validated ephemeral semantic summaries feed exact reviewed notes and intended-field readback against fixtures. Raw messages never enter the foreground conversation or shared memory; model helper storage is memory-only. Confirmed available-history complete-day evidence and summary-only existing-plan handoff are checked offline; reader deployment, full reconciliation, hosted attachment and measured real-model usefulness remain open |
| E15 negative cases/dormant helpers | N01/N02/N05/P13/B18 | Connector-neutral ephemeral extraction and explicit model futures exist; a separate advisor framework is not planned without a demonstrated need. No invented universal critic or automatic large-output summarizer |
| E16 existing user procedure | F02/B17 | Versioned discovery/selection exists; the host must admit the actual approved procedures with provenance. No full desktop migration importer or replacement generic runbook |
| E17 conditional modes/private services | T01–T11/B16 | Conditional task mechanics exist; opaque service behavior and ambient capture are not ported |
| E18 comparative effectiveness | N06/N08/F01/F08 | [Matched synthetic tasks](#live-codex-comparison) cover context delivery and execution. No equivalence claim across end-to-end work. |

**Usable-replacement gap.** The host can recover a decision, refresh a
current issue and revise a private brief in scripted runs. The combined
[acceptance case](#first-acceptance-case) still needs an end-to-end check of joint review,
a correction and a safe handoff. Proactive attention and provider delivery
have their own gates. A model subscription grants no business account access.

**Preserve intentional differences:** organizational knowledge does not grant private
history access; model proposals cannot approve themselves; uncertain dispatch is
never replayed; source failure is not checked-empty; no blanket RBAC engine, hidden
critic, mandatory swarm, or inherited permission bypass. Bounded helper calls and
point-of-use guidance are useful independent features, not proof of a quality gate
on every answer. Historical traces demonstrate particular work, not causal weights.

### Private recall

**H06 · Bounded private recall in the example Worker.** The foreground
[session object](../apps/cloudflare/host/SessionObject.ts) routes a read to
one private object. [Rust](../crates/runtime/harness/src/history/remote.rs)
checks the caller, directory revision, scope, read account and session class
before releasing results. A hit cannot approve work, publish memory or advance
a review cursor. See the [tool contract and limits](CLOUDFLARE.md#private-history).

- [Discovery](../crates/core/harness/src/session/recall.rs) uses the binding
  index, a continuation and an explicit gap during incremental backfill.
  With one matching record among 10,000 synthetic bindings, the indexed
  SQLite page returned one ID to Rust. The original registry list returned
  10,000 bindings before filtering. This compares steady-state SQL results
  only. It excludes migration, authorization, RPC and latency.
- [Reads](../crates/runtime/harness/src/history/remote/scan.rs) use nanocode's
  native log projection for short logs. A one-row query still has to fit
  the scan budget. Longer histories use the existing [range export](../crates/runtime/harness/src/history/export.rs)
  with visible omissions and compaction boundaries.
- Native and WASM checks cover migration, budget refusals, scope isolation,
  stale cursors and release checks, and compaction. The local Worker check
  uses synthetic identity and scripted Codex through `/api` after process loss.
  It verifies both reads, peer denial, unchanged review state and absence of
  a private marker from organization storage.

Local registry enumeration and management session lists still use the full
list. Production identity, provider behavior, preemptive deadlines and the
usefulness of the resulting brief require separate evidence.

### Current evidence

**B04 · Read-only GitHub Issues.** A host grants one scope and account,
then the member reviews the catalog and creates a private session. The
[Rust adapter](../crates/runtime/harness/src/evidence/github.rs) fixes the
queries, checks viewer and repository identity and supplies exact detail
arguments. A changed revision withholds the body. A page with a continuation
or missing prefix remains incomplete. See [installation and task limits](CLOUDFLARE.md#github-issues).

In local workerd, scripted Codex read an older shared note and saved a private
brief. It traversed two issue pages, encountered a changed issue, refreshed,
read the updated body and wrote revision two of the same brief. Readback
checked the corrected date, URL, source update time and unresolved dependency.
The check also refused a peer, inspected shared storage for source markers and
withheld a successful result after a catalog change.

**F05 · Tool failure recovery.** The same [scripted turn](../apps/cloudflare/checks/github.ts)
checks repair guidance for an invalid limit, an unavailable tool and a
detail ID from outside the current page. All three fail before transport.
A later HTTP 403 leaves coverage incomplete and withholds the response
body. The loop reads back the private brief without retrying the denied
read or switching accounts. The fixture specifies the calls and expected
revision. F01, F07 and M05 still require evidence of independent decisions
or human assessment.

### Human evidence

**M14 · Verified private input.** The local importer and [hosted reviewer](CLOUDFLARE.md)
read the same nanocode gates. Rust checks input identity and metadata before
extracting text. A matching private receipt establishes the original instruction
or its final queued edit. A bound steer needs its own receipt. Pending steers
and replaced text cannot ground a proposal. Task, timer, action and subagent
continuations stay out of the human evidence even if they contain a request.

[The shared contract](../checks/intent-contract.rs) writes native gates and runs
the review controller in both builds. A generated-only page costs no review
attempt. Missing receipts, mismatched content, unknown metadata and unbound
changes leave the cursor unchanged. Approved publication remains a separate
human decision. The test establishes source attribution for supported records.
It does not measure whether a model interprets a correction correctly.

### Hosted review reconciliation

The consolidation workflow and context/memory deep dive emphasize orienting in
existing memory, updating a concept rather than duplicating it, preserving the why
behind corrections, keeping uncertain interpretations visible, and verifying the
saved note and index. These map to M03/M07/M11: the hosted API searches and reads
current notes, edits a full audience-specific replacement, retains private evidence
and uncertainty, and verifies the canonical note/index through Rust CAS receipts.
The shared-memory approval boundary is an intentional organizational adaptation,
not a claim that the original file-writing workflow required this exact approval model.

`checks/intent-contract.rs` checks input provenance before any proposal.
`checks/review-contract.rs` checks native/WASM typed target validation, approval, conflict rereview, preserved
edits, immutable retries, private provenance separation and old-state migration.
`apps/cloudflare/checks/review.ts` checks the real Cloudflare object/RPC path with
all four fixture backends, including overlapping pages in two private sessions,
process loss and a lost publication response.
Presentation is outside the backend scope. Automatic concept matching
and real learning quality remain separate gaps.

**M11 scope.** [Authenticated Worker checks](../apps/cloudflare/checks/host.ts)
cover linked sessions, contributor denial and exact cursor coverage. The
four-provider fixture compares two proposed replacements against the full
current note, kills the process during collection, refuses a second owner
and requires acknowledgment. After a member saves a separate copy, it
verifies the canonical revision, index and peer readback. The outstanding
proposal is now stale. Pausing its source before confirmation withholds
the whole comparison.

Unknown observation times stay unknown. A newer timestamp does not settle
a conflict. Input review checks retention and compaction independently.
The comparison reads private correction proposals only. It cannot merge
different note IDs, reconstruct missing evidence or publish a winner.

## Adjacent open items: scope decisions

M09 and M18 wait until after Partial work. The other rows record adapter, SDK
or product boundaries so they do not reappear as foundation work.

| IDs | Decision and ownership |
| --- | --- |
| M09 | **After the Partial queue.** Opt-in exact-account connection learning uses bounded read-only sampling and the existing private proposal/review path. Reconnect must not renew consent, republish data or start recurring work. |
| M18 | **After the Partial queue.** Treat a learned connector guide as a proposed versioned procedure change, with source evidence, human approval and observable refresh. No autonomous self-modifying prompt files or separate guide-learning service. |
| C04 | **Adapter-only.** Exact provider-message watch/match/cancel/expiry belongs to an installed source adapter using S4 events. A timer is not proof of a reply. No generic inbox watcher or automatic monitoring of every account. |
| M17, B06 | **Do not build in the foundation.** Contact synchronization, person enrichment, deliverability and relationship graphs are optional domain integrations. Retain stable account-qualified references; do not implement heuristic name merging. |
| B10, B11, B13 | **Reuse, do not rebuild.** Browser/computer and credential refresh come from nanocode/host adapters. Browser account/profile isolation and session ownership are mandatory admission checks if enabled; shared cookies must not be presented as isolation. |
| B14 | **Do not build an installer.** Host-directed recovery is B12/B19. Installing executables or changing connector configuration needs its own reviewed host workflow, not an autonomous harness repair agent. |
| B16, C12 | **Do not build ambient capture or a mobile product.** Explicitly submitted input already has a scoped path. OS observation/screenshots/background capture require a separate product and consent decision. |
| B17 | **Do not build a full reference-product migration.** Reuse explicit source/procedure imports with provenance and omissions; never import private transcripts/preferences globally. A future bulk importer needs a concrete inventory and retention requirement. |
| C02 | **SDK reuse.** Keep nanocode as the sole owner of native background/subagent notifications; test integration when a workflow uses them, not another wake service. |
| G04, G05, G08 | **Separate release/host acceptance.** Generic hooks already live in Rust; the SDK's full gate and production authenticated hand acceptance are not closed by this ledger audit. No new SDK primitive is presumed for S1–S5. |

### Credential diagnostic boundary

Under B12/B19, local Settings distinguishes missing credentials
(`signed_in: false`) from invalid/unreadable storage (`signed_in: null`, unavailable
state and redacted error code/message). An unavailable status is not signed out. Isolated absent, malformed JSON, invalid token, directory-as-file and synthetic
valid-credential fixtures check both preflight and repeated HTTP reads. They verify
unchanged storage, owner-only controls and no automatic sign-in or inference.
A status read leaves settings and execution consent unchanged. B12 reports catalog and attachment status independently of inference.
B19 covers guided connector recovery.

### Remaining backend acceptance

Use three separate questions when moving a row to Checked.

1. **Does the Rust contract work?** Compare the native and WASM result or
   refusal, including state after restart.
2. **Can the intended host use it?** Enter through the authenticated route,
   inspect actual tool inputs and read back durable state. An optional adapter
   fixture cannot close a host integration gap.
3. **Did it help a person finish the job?** Inspect the work product, source
   coverage, interventions and unresolved facts. Record model, workload,
   authority and build. A scripted provider cannot answer this question.

A mechanical host contract requires the first two checks. Keep the
third as a separate validation row. A deployment claim also requires evidence
from the deployed host. The [paired comparison](#live-codex-comparison)
and [offline checks](#offline-evaluation-coverage) answer different questions.

## Implementation order

S1–S5 name workstreams. S01–S08 are separate space contracts. The S1
catalog, [H06 recall](#private-recall), [B04 current evidence](#current-evidence)
and [M14 attribution](#human-evidence) are available for the case below.
The proposed [decision brief](#first-acceptance-case) combines those paths with
H07 checkpoints, H08 gap detection, M13 corrections and M11 joint review.

### Remaining work

Each Partial ID appears once here. Finish and validate the core work in
order. Keep adapter and upstream gates separate. Record the missing evidence
if a gate requires external access and continue with the next eligible item.

| Order | Scope | Exit check |
| --- | --- | --- |
| 1 | **Validation** (M08, F01, F07, M05) | Check correction quality against human labels and exercise the decision brief. Keep human, live and mechanical evidence separate. |
| 2 | **S3 transient inputs** (P12) | Verify disposable hosted file handling without transcript or learning writes. Validate F08 and A10. |
| 3 | **Shared spaces** (S04, S05, S07) | Check contributors at dispatch, route space review and history, and purge transcripts before exposing deletion. Keep Worker execution disabled until admission passes. Space tasks also depend on S4. |
| 4 | **S4 execution** (C10, T10, T11) | Exercise missed wakes, cancellation and process loss around dispatch and settlement under the configured quota. Retry only settlement after uncertain dispatch. Validate T02. |
| 5 | **S5 attention** (M10, C06, C07, C11) | Use current planning decisions when proposing work. Preserve per-source coverage and independent pauses. Approve recurrence separately and track terminal results and verified effects. |
| 6 | **Helper validation** (B18) | Demonstrate a quality or cost problem before expanding helpers. |
| Adapter | F03, P15, A08, B03, B07 | Check each enabled adapter against its own evidence and permission requirements. Keep connector details out of the foundation. |
| Upstream | G04, G05 | Qualify the Rust and wrapper changes together before replacing the pins. |
| Optional CRM | W02, W09 | Require authorized reader and human acceptance. Keep personal workflows outside foundation development. |

### Planned Open

After Partial work, M09 and M18 can reuse S1 account evidence and S3
review. Reconnection must never renew consent. A learned procedure revision
needs explicit approval and observable refresh.

### First acceptance case

**Update an existing decision brief after a change of plan.** Use synthetic
data first. One member recorded a constraint in a private conversation.
An approved organization note contains the previous date. A newer, authorized
document corrects the date but leaves one dependency unresolved. A teammate
needs a safe handoff. There is already a brief and a pending draft.

1. Start a fresh private session after restart. Locate the earlier decision,
   check the current document and explain the conflict. Use the selected
   procedure, actual account and latest authorized evidence.
2. Revise the existing brief at its current revision. Read back the ID,
   revision, changed date, evidence and remaining dependency. Keep the draft
   pending. Do not create a second brief or claim delivery.
3. Propose a correction to the existing note. A person reviews the exact
   audience-safe text. Only after approval should a second member retrieve
   the new shared revision. Inspect that member's actual requests and durable
   records for private excerpts, source bodies and transcript identifiers.
4. Repeat with an inaccessible source, a superseding edit and a revoked
   caller. Require an explicit gap or refusal, no stale overwrite, no
   fabricated completion and no automatic replay. An unresolved dependency
   can lead to a concrete question or a recorded, unstarted task.

This is a proposed end-to-end acceptance case, separate from the frozen
graders. First trace the existing path and record the earliest divergence.
Retained imports exercise the private workflow. The issue adapter covers the
freshness path with synthetic data. A live account and human assessment are
still needed for the full case.

## How to validate each delivery

Start with existing [contract checks](#verification-map). Preserve history,
scope isolation and restart checks through Rust and local workerd. Repeat the [decision brief](#first-acceptance-case) from
identical starting state with a different caller and with access revoked.
Compare actual provider requests, canonical records and the answer. Record
which facts were retrieved, which were missed, what needed a human and where
the first wrong decision occurred.

Keep [Nanoeval](SDK.md#offline-nanoeval) tasks, grading and denominators
fixed while changing the product. Review new scenarios separately. Compare
complete matched arms on the same build, including errors, tool calls,
interventions and cached and uncached input. Inspect useful outcomes as well
as exact grader results. Live calls, connector access, publishing, effects
and deployment require their own authorization.
