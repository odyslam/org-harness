# Capability ledger

**Can one person correct a decision once and trust the next colleague
to use it?** The [release exercise](#first-acceptance-case) follows five
members through conflicting dates, a concurrent edit and a pending message.
Local workerd checks the resulting state with scripted choices.
In the [latest launch trial](#launch-trial-after-recovery-changes), the
harness refreshed and verified the engineer’s existing checklist on all
four first attempts. Three of four complete launches passed unaided.
The same two synthetic cases ran twice each.

Use the [outcome targets](#organizational-week) to evaluate independent work.
Use the table below to find implemented contracts and their limits.

| Scope | Checked | Partial | Open | SDK | Intentional | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Foundation | 87 | 0 | 0 | 3 | 13 | 103 |
| Shared spaces | 7 | 0 | 0 | 0 | 1 | 8 |
| Backend portability | 6 | 0 | 0 | 2 | 0 | 8 |
| Optional CRM | 13 | 0 | 0 | 0 | 0 | 13 |
| All capabilities | 113 | 0 | 0 | 5 | 14 | 132 |

The eight [research findings](#non-features-to-preserve) are separate
from the 132 capabilities. Counts give equal weight to very different
contracts. They cannot measure product readiness. The [verification map](#verification-map)
lists checks for every Checked ID. [Scope decisions](#scope-decisions)
explain the five SDK dependencies and fourteen deliberate exclusions. [Earlier paired results](#live-codex-comparison)
measure different builds.

| What works today | Where the evidence stops |
| --- | --- |
| Native guards refresh authorized memory indices and task state. Reviewed procedures, account identity, server guidance and selected import references survive scripted compaction. | Four native backends and local workerd fixtures. The example Worker serves Claude and Codex. One-time binary inputs and recovery during compaction remain open. |
| The example Worker supports paged private recall in foreground chat. Local history stays separate. | Scripted Codex recovered an earlier turn after a Worker restart. Recall quality on conflicting evidence and production routing remain unverified. |
| Shared notes have explicit audiences, revision checks and publication receipts. Hosted private review starts paused and can run on a schedule. | Linked private sessions compare suggestions for the same note. A member resolves conflicts and approves a separate copy. Semantic matches across different note IDs remain unverified. |
| The example Worker routes owner task delegation, one-shot event signals, answers, timed follow-ups and acceptance. A trusted adapter can report a verified action and later match a direct reply to a private watch. Team commands also expose draft editing and copy endorsement. | Owner task flow checked with scripted Codex. Endorsing copy cannot send it. The optional aggregate quota survives a local process restart. Provider webhooks and production recovery remain open. |
| Members can post attributed space messages, review selected posts for shared memory, edit versioned documents and answer or accept existing tasks. The local desk can answer an explicit mention. | Hosted space agents, dispatch and deletion of native transcripts remain gated. Space draft review requires an explicit host grant. |
| The Worker can refresh a changed issue, revise an existing brief and draft, and [sample assignments](CLOUDFLARE.md#connection-learning) under separate consent. | Scripted Codex and synthetic GitHub responses. Live account access, autonomous source choice and human assessment remain open. |

Rust applies organizational policy inside nanocode’s inference loop.
The [matched forks](SDK.md#why-the-current-pins-use-forks) still supply
generic lifecycle and hosting capabilities. Upstream release qualification,
deployment and effectiveness on real work remain separate gates.

## Status meanings

- **Checked:** the named mechanical contract has credential-free automated checks. This does not establish model effectiveness or production readiness.
- **Partial:** working pieces exist, but the row's full behavior or integration remains incomplete.
- **Open:** no working application implementation of the described behavior.
- **SDK:** reuse nanocode's existing primitive. Its availability alone does not prove application integration.
- **Intentional:** retain the useful lesson without copying unsafe, dormant, incompatible or unproven mechanisms, or leave a domain integration, device service or presentation outside this backend.

Default checks use scripted models. A schema, prompt or available SDK primitive
alone cannot close a row. Live model quality, deployment and business outcomes
need separate evidence.

Run `scripts/check-ledger` after changing a row. It checks numbering, counts,
queues, verification references, scope decisions and local links. It checks
the map. Run the referenced checks to verify behavior.

## Current open foundation gates

There are no Open or Partial capability rows. [Exact reply watches](TASKS.md#direct-reply-watches)
use the task inbox and scheduler. They need a trusted host to observe a provider.
The [scope decisions](#scope-decisions) identify what stays outside this backend.
[Live acceptance](#remaining-backend-acceptance), released dependencies and a broader
[organizational trial](#organizational-week) still require separate evidence.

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
| F01 | Deliver a work product with a verifiable revision and outstanding dependencies. | [Operating instructions](../packs), versioned [roles](../crates/runtime/desk/src/roles.rs) and the native operator. [B04](#current-evidence) checks a scripted brief revision. | Checked | The [launch trial](#the-first-independent-trial) checks whether a model revises a saved brief and pending draft in place. Human assessment of usefulness remains open. |
| F02 | Read the user's actual procedures rather than invent a new workflow. | Rust versioned `catalog`, `ProcedureRegistry`, `ContextSnapshot`; [bounded discovery](PROMPTS.md#session-continuity) and exact-revision reads in native loops | Checked | The [matched case](#live-codex-comparison) supplies a selected procedure. The [launch trial](#the-first-independent-trial) leaves a current guide unselected alongside a retired alternative. Assess discovery across more departments. |
| F03 | Prefer reviewed structured sources. Leave browser fallback to the host. | Host-reviewed account/capability catalog, exact installed tool contract validation and explicit health | Intentional | [Tool checks](../crates/org-harness/tests/workflow.rs) respect the installed surface. Exclude automatic browser fallback. The adapter owns account isolation and health. |
| F04 | General computation, file joins and scripts complement business tools. | [Rust staging](../crates/integrations/workbench/src/artifacts.rs) resolves exact private files and validates a single named output, then saves by revision with readback. Nanocode supplies scratch, shell and remote calls. | Checked | [Local](../apps/local/src/backend/checks.rs) and [hosted](../apps/cloudflare/checks/hand.ts) checks exercise direct tools and Code Mode, including restart on the Worker. Pi supports local computation only. No persistent terminal or automatic redispatch. |
| F05 | Inspect failures, repair arguments and continue useful work. | Nanocode returns unsupported calls. The [Rust issue adapter](../crates/runtime/harness/src/evidence/github.rs) gives argument and refresh guidance. [Scripted Worker recovery](../apps/cloudflare/checks/github.ts) continues with private readback after a denied read. | Checked | [Portable checks](../checks/github-contract.rs) reject malformed inputs. The installed adapter exercises stale IDs, changed issues, missing tools and denied access. Automatic retries and authority expansion are excluded. M05 covers independent judgment and P15 covers other adapters. |
| F06 | Return useful files/URLs through a deliverable interface. | [Scoped artifacts](DELIVERABLES.md#opaque-binary-delivery) support bounded, opaque uploads, integrity inspection and exact private download. Both hosts use the same Rust Team operations. | Checked | [Local HTTP](../scripts/check-team) and [Worker HTTP](../apps/cloudflare/checks/host.ts) check private scope and restart. No external link is fetched or marked verified by delivery. No public URL or format viewer. |
| F07 | Expose progress and preserve a reviewable handoff with evidence and blockers. | Role packs, public turn progress and task outcomes. The [brief check](#current-evidence) inspects the resulting document. | Checked | The [handoff](#first-acceptance-case) retains legal review and rollback requirements. Whether a teammate can act without re-explanation needs human evaluation. |
| F08 | Separate delivery, readback and source coverage. | Action receipts and task states | Checked | [Action checks](../crates/org-harness/tests/actions.rs) and [issue coverage](../checks/attention-contract.rs) verify separate receipts. Live field correspondence belongs to each writer. |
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
| P09 | Hook failures fail closed; interrupted hooks are not silently repeated. | [Pinned SDK](SDK.md#why-the-current-pins-use-forks) lifecycle receipts and simulator checks. [Composition](../crates/org-harness/tests/backend.rs) rejects missing guard support. | Checked | The [request limit diagnostic](#request-limit-recovery) checks a separate host interruption. Production recovery at each phase and SDK release qualification remain open under G04. |
| P10 | Configuration changes need effective refresh, not new wrapper objects. | Rust catalog pins account/configuration, procedure bodies, capability descriptions/schemas and exact backend/model; installed-contract check and current-authority hooks/egress | Checked | Actual native next-call/restart checks cover reviewed replacement, not hot swap. Hosts still own tool-mode/effort, secrets, routing and transports; a newly exposed setting must receive its own effective-change check. Old sessions/tasks fail closed after catalog drift, never rewrite history. |
| P11 | Compaction restores selected procedure, identities and unresolved work. | [Bound identities and fresh session references](PROMPTS.md#session-continuity), local manual compaction and hosted automatic compaction across all four backends | Checked | Synthetic transport. Next-turn references do not establish immediate mid-turn restoration of dynamic state, real summary quality or crash recovery during compaction. |
| P12 | Attachments, server instructions and task reminders are effective context. | [Selected imports](PROMPTS.md#selected-documents), [reviewed account guidance](CATALOG.md#server-guidance) and task references survive compaction. [Disposable inspection](PROMPTS.md#disposable-attachment-inspection) uses portable Rust admission and one tool-free local nanocode turn. | Intentional | Keep hosted inputs explicitly retained and selected. Disposable file questions stay local. Exclude transient uploads through the pinned Worker’s durable gate log because it would retain the private input. |
| P13 | Optional advisor calls are explicit, not a mandatory critic. | Native model/tools can compose bounded helpers | Intentional | No hidden universal critic; the application helper interface is tracked separately in B18 |
| P14 | A reviewed replacement creates a new immutable session, not a rewritten conversation. | Local and hosted Rust session APIs; `SessionRegistry::prepare/claim_start`, stale review rejection and same-ID receipt recovery | Checked | H06 covers bounded discovery and history scans. C05 pages private receipts at an exact revision. A startup claim cannot prove model completion. |
| P15 | Give actionable typed errors for installed tools. | Installed-tool guidance and typed repair errors | Intentional | [Repair checks](#current-evidence) refuse malformed calls before transport. Exclude automatic path, permission or account guessing. Safe argument repair belongs to the installed adapter. |

## Memory and learning

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| M01 | Keep transcripts, sources, semantic memory, preferences, actions and attention distinct. | Separate Rust stores and private session gate logs | Checked | Retention/deletion across backups and future connectors |
| M02 | Shared organizational knowledge with narrower project/personal boundaries. | `core/harness/src/organization`, scoped memory access | Checked | Production identity; multiple project memberships per principal |
| M03 | Default reusable knowledge to organization scope only with publication authority. | Local and authenticated hosted review APIs; explicit audience, separately saved copy and Rust approval | Checked | Human sanitization and live deployment remain unverified; no automatic raw transcript publication |
| M04 | Index first, retrieve relevant bodies, avoid universal note injection. | Memory index pages, `memory_search`, `memory_read` | Checked | Retrieval relevance and semantic recall on real tasks |
| M05 | Surface stale facts and bind fresh detail to the exact source. | Observation and save times, source tools and [current issue lookup](#current-evidence) against an older note. | Checked | The [issue workflow](#current-evidence) rejects changed detail and updates the brief. The model’s independent choice to refresh needs real use. |
| M06 | Preserve provenance and distinguish inference from observation. | Note provenance, exact source revisions, uncertainty | Checked | Retained provenance is metadata, not authentication of an external source or proof that an interpretation is true. Semantic extraction quality and external source identity remain unverified. |
| M07 | Turn a discovered contradiction into a reviewed correction of the existing concept. Verify the index and saved revision. | [Foreground issue evidence](CLOUDFLARE.md#source-corrections), [imported evidence](../crates/runtime/harness/src/desk/tools.rs) and [verified human statements](../crates/runtime/harness/src/memory/hosted.rs) have distinct proposal paths. Each requires review. | Checked | [Source checks](../checks/correction-contract.rs) cover stale evidence, access, pause and revision conflicts. The [Worker](../apps/cloudflare/checks/decision.ts) checks private receipt recovery and a colleague updating an older checklist from the approved correction. One connector, scripted judgment. Assess inference quality and usefulness independently. |
| M08 | Allow abstention, require proposal evidence and separate publication approval. | Bounded reviewer, `org_learning_propose`, candidate review | Checked | [Review checks](../apps/cloudflare/checks/review.ts) cover a no-signal finish, private proposals and explicit publication. Precision, missed corrections and abstention quality require human labels. |
| M09 | Learn narrowly on connection from the exact account. | [Connection learning](CLOUDFLARE.md#connection-learning) samples one page of open assignments for the reviewed viewer. One-time consent, two distinct citations and personal review are required. | Checked | Scripted GitHub and Codex. Reconnecting starts no sampling. A pause invalidates prior grants. Other sources and real inference quality remain unverified. |
| M10 | Learning and heartbeat activation are independent; opt-out stays disabled. | Independent local controls, paused-by-default hosted `memory_review` and a separate [attention grant](CLOUDFLARE.md#scheduled-attention) bound to the switch generation and catalog pin. | Checked | [Portable checks](../checks/attention-contract.rs) change the account, reopen SQL and toggle attention off and on with learning disabled. A new grant is required. No connect event enables either path. |
| M11 | Periodic review consolidates corrections with a lock and incremental cursor. | [Rust coordination](../crates/runtime/harness/src/memory/hosted/consolidation.rs) compares pending corrections for one member, project and account. [Linked sessions](CLOUDFLARE.md#joint-correction-review) keep their own cursors. One coordinator checks current notes and source revisions on its review schedule. | Checked | [Worker checks](../apps/cloudflare/checks/review.ts) cover exclusive ownership, interruption, competing and stale proposals, pause before release and reviewed readback. Exact note IDs only. No automatic semantic merge or publication. M08 covers quality. |
| M12 | Interrupted review is incomplete, not successfully empty. | A dispatched review needs source, memory, finish and completion receipts. A complete window with no eligible human input advances without a model attempt. Incomplete or unverified input cannot advance. | Checked | [Review checks](../checks/intent-contract.rs) cover generated-only and unverifiable windows. [Worker checks](../apps/cloudflare/checks/review.ts) cover interruption, timeout, pause and revocation. Production faults and monetary reconciliation remain open. |
| M13 | Semantic memory types describe concepts, not the connected app. | Local and [hosted](CLOUDFLARE.md#hosted-proposal-review-api) review use `LearningTarget`. A hosted correction needs a read of the exact space, note, revision and kind, a human excerpt and a conflict explanation. | Checked | [Native/WASM contract](../checks/review-contract.rs) rejects unread, changed, forgotten and mismatched targets. The host rereads before staging. A private suggestion grants no publication authority. Human assessment of the match remains under M08. |
| M14 | Learn from genuine human input. Historical instructions grant no current authority. | [Human evidence](#human-evidence) matches nanocode gate IDs, roles and text to private chat or local CLI receipts. Hosted proposals require an exact excerpt. | Checked | Applies to supported private learning inputs. The contract writes keyed changes directly to gates. No endpoint submits edits or steers. No shared-space review or automatic recovery of unverifiable legacy inputs. |
| M15 | Sources may be incomplete, unavailable or checked-empty. | `evidence.rs`, source coverage and pagination checks | Checked | Apply same contract to every live adapter and sweep |
| M16 | Retrieve authorized notes by relevance and check freshness at use. | Scoped index and body reads, current membership checks and pinned revision checks. | Checked | The [Worker handoff](#first-acceptance-case) scripts the lookup. The [launch trial](#the-first-independent-trial) tests independent retrieval with a returning engineer and a fresh conversation. Larger indices and new workflows remain open. |
| M17 | Contact lookup is separate from relationship/context learning. | Account-qualified sources and reviewed notes stay separate. | Intentional | No directory or automatic merge by name. A contacts adapter must resolve ambiguous identities. |
| M18 | Connector-specific learning can improve a reusable guide. | [Connection guides](CATALOG.md#reviewed-connection-guides) compare source references and previous instructions, then require an edited replacement and independent approval. | Checked | The pin changes on approval. A new Worker conversation receives the selected guide. One read adapter and one guide per account. No autonomous catalog changes. |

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
| G04 | Reuse the pinned Rust lifecycle hooks. | [Rust proposal #1635](https://github.com/nanocodexyz/nanocode/pull/1635) covers turn start, resume, pre-tool, stop and interrupted hook failures. Native/WASM results match on seeds 1, 17 and 101. Five mutations detected. | SDK | Draft. On fork 6df98b6f9, 35 simulator jobs failed and nine canaries were missed. All 44 exited with the same codes in the upstream 4492fcd4a diagnostics. Claude memo peak measured 3,527,672 bytes against 3,526,518 allowed. Upstream also exceeded that limit at 3,527,632. SDK release qualification stays open. |
| G05 | Reuse the pinned SDK wrapper for native request execution. | [Wrapper proposal #347](https://github.com/nanocodexyz/nanocode-ts/pull/347) carries the Rust callback through Cloudflare. Chat, tasks and review use SDK exact-request execution. Package boundary and four-provider workerd checks pass. | SDK | Draft. Resolve the upstream patch fixture build and qualify a released pair. Keep private settlement and alarm updates atomic. |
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
| S03 | Space proposals wait in a shared queue any contributor can accept, recording the reviewer. | [Space learning](LOCAL-DESK.md#space-learning) on both Team APIs uses `SpaceMember` and the existing proposal store. | Checked | A contributor selects one canonical post. Any contributor can review it. Only the original reviewer can reconcile an interrupted write with current authority. Publishing to organization memory requires their own grant. No automatic space history sweep. |
| S04 | Space-owned drafts, tasks and documents record the contributor who approved, answered or accepted. | Local and hosted [document revisions](DELIVERABLES.md#space-documents) retain authors across edits and restart. [Task decisions](TASKS.md#space-task-decisions) use `SpaceMember`. [Portable checks](../checks/desk-contract.rs) verify answer and acceptance identity, stale and viewer denial and read-only archive. | Checked | [Draft approval](LOCAL-DESK.md#space-writers) and [host controls](../apps/cloudflare/checks/host.ts) check attribution, revocation and review without dispatch. Space agent execution is outside this control path. |
| S05 | Isolate space memory and list space foreground sessions for current members. | `MemoryAccess::shared` and `member_history_tool`. The [Team catalog](LOCAL-DESK.md#space-history) pages exact space/account foreground IDs on both hosts. [Desk checks](../checks/desk-contract.rs) cover stale cursors, archive access and background exclusion. | Checked | [Worker checks](../apps/cloudflare/checks/host.ts) cover an empty space catalog and member removal. Local mentions check real reply linkage. Hosted space agents are disabled. |
| S06 | A space never uses a member's private connected account. | [Space writer controls](LOCAL-DESK.md#space-writers) require one exact host grant for connected review. [Native/WASM](../checks/desk-contract.rs), [local HTTP](../scripts/check-team) and [Worker](../apps/cloudflare/checks/host.ts) cover account, scope, expiry, revocation, connection changes and attributed approval. | Checked | Host-configured authority only. No provider probe or dispatch. Execution requires fresh checks against the live connection and reviewer at claim time. |
| S07 | Archive and reopen shared work without claiming transcript erasure. | [Archive and reopen](LOCAL-DESK.md#archive-and-reopen) on both Team APIs and the Workspace adapter. Core [purge](../crates/core/harness/src/spaces.rs) retires session IDs atomically. [Checks](../crates/org-harness/tests/spaces.rs) cover recovery and denied reuse. | Intentional | Exclude destructive host deletion. The current host cannot verify native transcript removal. Retiring an ID only blocks reuse. |
| S08 | Members can post attributed messages. Only the local desk can run an explicit agent mention. | `spaces::SpaceMessages`; desk `space_create`/`space_member`/`space_messages`/`space_send`/`space_stop` in the shared `Team` handler; local desk runs mentions through `SpaceTurns` and `Brain::for_space_turn` in the space's own session | Checked | The Worker reports mentions as unavailable. A local second mention cannot steer a running reply. |

## Actions and review

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| A01 | Prepare a typed durable work product before human approval. | `actions.rs`, `ActionTools`, local desk | Checked | Real platform/account/destination adapters |
| A02 | Discover canonical actions across sessions before creating another. | [Bound account index](PROMPTS.md#draft-awareness), `actions_page` and exact `actions_read` | Checked | [Native and WASM](../checks/action-page-contract.rs) find a pending draft beyond dismissed work with both item and byte limits. Full desk snapshots and `actions_list` can still exceed budget. No semantic deduplication or team-wide discovery. |
| A03 | Revise the same ID at the exact revision. Edits invalidate review. | Action revision CAS and shared Team edit commands | Checked | [Across a restart](#first-acceptance-case), the same private draft ID and destination survive revision. A stale endorsement fails. Check account and attachments per writer. |
| A04 | Reply requires structured conversation and parent-message identifiers. | Typed `Destination`; nonempty identifier validation | Checked | An adapter must ground those identifiers in an observed account-bound thread and preview, then verify actual provider threading semantics. Stored strings alone are not an observation receipt. |
| A05 | Human sees current copy and context. Copy approval cannot send. | Rust Team `copy_preview`, `draft`, `revise`, `endorse`, `dismiss_action` and `snapshot`. Authenticated local and Worker HTTP checks cover exact revision and copy changes. Worker checks also cover peer denial, restart, invalidation and dismissal. | Checked | The member sees the account, destination, task, origin and payload digest. An endorsement leaves the action pending with `send_authorized: false`. Provider execution needs a separate connected approval. |
| A06 | Model cannot approve, send or accept on the user's behalf. | Restricted manifest, separate host command path | Checked | Audit every new connector and host command against this boundary. |
| A07 | Dismiss only explicit abandonment; never unsend or hide uncertain execution. | `actions_dismiss`, lifecycle restrictions | Checked | Intent quality remains model policy; real provider cancellation is separate |
| A08 | A claim, provider acceptance and verified readback have different evidentiary value. | [ActionState](../crates/core/harness/src/actions.rs) moves to `Executing` on claim. The ticket records an attempt. It cannot prove the provider received it. | Checked | [Action checks](../crates/org-harness/tests/actions.rs) separate acceptance from verified readback and reconcile uncertainty without retry. Actual provider identity and intended fields require adapter evidence. |
| A09 | External actions need account routing, previews and versioned schemas. | [Message v1](../crates/core/harness/src/actions/writer.rs) maps the existing action format to the exact account, connection revision, destination, payload and reviewed revision. A disconnected copy preview cannot authorize dispatch. | Checked | [Native and WASM](../checks/desk-contract.rs) compare the approved preview through claim, receipt and readback. [Action checks](../crates/org-harness/tests/actions.rs) reject drift. A08 covers real provider evidence. |
| A10 | Separate a reviewable task outcome, human acceptance and verified external effects. | Outcome language, reviewable task handoff | Checked | [Task checks](../scripts/check-tasks) and [Worker readback](../apps/cloudflare/checks/host.ts) keep the stages independent. The person responsible judges business success. |

## Attached tasks

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| T01 | Task attachment is conditional; bind current task in the host. | `TaskTools`, exact binding, `task_start` context | Checked | Hosted exact-event permit is connected; real provider intake remains unverified |
| T02 | Persist the job, rationale and description across delegation and follow-up. | `TaskDetails` persists title, rationale and description. Success criteria and constraints rely on the description and role guidance. | Checked | [Catalog checks](../crates/org-harness/tests/task_catalog.rs) preserve task details, scope and revision. A person judges whether the constraints and success criteria in the description are adequate. |
| T03 | Record, revise and dismiss canonical unstarted tasks across sessions. | `tasks/catalog.rs`, native CLI and local task API | Checked | Cross-department task visibility if explicitly authorized |
| T04 | Starting work requires explicit human intent. | [Desk contract](../checks/desk-contract.rs) checks that recording alone cannot run work and explicit start admits it once. [Delegation](../checks/planning-contract.rs) records and starts atomically. | Checked | [Model catalog checks](../crates/org-harness/tests/task_catalog.rs) exclude start and acceptance. Keep external effects separately approved. |
| T05 | Questions persist and answers resume the exact task. | Typed requests, exact answers and same-session hosted Codex continuation | Checked | Shared-space sender admission remains separate. |
| T06 | Update/delete a pending question without losing identity. | Exact question ID/revision and reassessment event | Checked | Keep one active question. A new answer must match the pending request and exact revision. Concurrent independent questions need separate tasks. |
| T07 | One-shot external follow-up is distinct from recurring automation. | Due/update/cancel state and same-session continuation | Checked | One stop condition per task. [C04](TASKS.md#direct-reply-watches) handles direct replies separately from timers. No parallel watches on one task. |
| T08 | Stop only after durable question, follow-up or reviewable handoff. | Native Rust Stop hook and task state | Checked | [Reviewable](TASKS.md#lifecycle) stores a summary. The guard does not inspect the referenced work. Compare the claimed revision, coverage and effects with canonical records before counting an outcome. |
| T09 | Reviewable is distinct from human acceptance. | Hosted owner acceptance after review and refusal for an unrelated member | Checked | Validate real workflow decisions. |
| T10 | An authorized worker can execute tasks while the desk stays available. | Local worker, Rust owner pass, [cross-session quotas](TASKS.md#hosted-task-quota), SDK wake indexes, session driver and independent acknowledgment recovery. | Checked | [Worker checks](../apps/cloudflare/checks/host.ts) exercise signed cancellation after dispatch. [Recovery](../apps/cloudflare/checks/host-tasks.mjs) covers interrupted handoff, settlement and acknowledgment. Production faults remain unverified. |
| T11 | Per-event permits survive state changes without renewing old authority. | Rust checks the latest event, reservation, original start and timeout before provider admission. Cold settlement rejects withdrawn success. [Transport checks](../apps/cloudflare/checks/host-tasks.mjs) withdraw at both dispatch awaits. [Worker HTTP](../apps/cloudflare/checks/host.ts) cancels after a tool read during the next scripted Codex request. | Checked | [Account loss](../checks/attention-contract.rs) revokes and reconnects the reviewed account across cold restart. The old event cannot charge again or settle as success. A sent request can still have effects. |

## Continuation and attention

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| C01 | Persist a matching external event before wake and resume the originating task once. Distinguish enqueue from consumption. | [Owner signals](TASKS.md#one-shot-event-waits) start recorded tasks. [Verified action waits](TASKS.md#verified-action-waits) resume active work through the existing task inbox. | Checked | Match scope, task, session, catalog, account, connection, reviewer, action, draft revision and payload. Require a finished originating attempt. Duplicate readback cannot repeat the turn. A trusted writer supplies evidence. Provider reply matching belongs to C04. |
| C02 | One owner delivers native background-task notifications. | Nanocode native task/subagent runtime | SDK | App-level long background-work acceptance without duplicate reentry |
| C03 | Never replay dispatched or uncertain effects because a lease expired. | Action reconciliation, task worker attempt records | Checked | Production faults at every remote boundary |
| C04 | Reply waits match exact messages, can cancel, and distinguish timeout. | [Exact reply watches](TASKS.md#direct-reply-watches) use the verified action, settled task, private host callback and nanocode inbox. | Checked | The owner arms or cancels one watch. A matching receipt or deadline resumes once. A live adapter must authenticate the observation. Expiry cannot prove silence. |
| C05 | Human/browser waits are not inactivity failures. | [Private receipts and waits](CLOUDFLARE.md#private-receipts-and-waits) in Rust `ConversationLog`. Local HTTP and scripted workerd exercise human and browser waits, scoped paging, interruption, restart, stale reply and revocation. Attached tasks retain separate questions. | Checked | A handoff ends active execution and survives until an authorized next turn. [Hosted request limits](CLOUDFLARE.md#api-admission-and-recovery) block last-call tools and preserve saved drafts across explicit continuation. Active turns retain host deadlines. No browser control, automatic approval or suspended live provider request. |
| C06 | Use a stable handoff, recent work metadata and account map for a fresh attention check. | [Rust attention](../crates/runtime/desk/src/desk/team/attention.rs) uses scoped tasks, attempt times, action states, planning suppressions, the account map and changed open issues. One fresh tool-free SDK turn runs when needed. | Checked | [Worker checks](../apps/cloudflare/checks/host.ts) cover proposal, silence and separate owner start. [The prompt](../crates/runtime/desk/src/desk/team/attention/context.rs) omits transcripts. Activity alone cannot trigger a proposal. Measure missed changes and items already handled elsewhere. |
| C07 | Advance sweep anchors only with truthful coverage/effect receipts. | [Import coverage](LOCAL-DESK.md#import-coverage) tracks learning and attention independently. [Issue sweeps](../crates/runtime/harness/src/evidence/github/sweep.rs) check account, page chain, count and identities with `SourceReader`. | Checked | [Portable checks](../checks/attention-contract.rs) reject drift, repeated IDs, stale prefixes, page exhaustion and changed viewers. A prior checkpoint survives a failed sweep. Coverage is independent of model completion and external effects. |
| C08 | Suppress unchanged backlog; changes may resurface it. | [Private planning](LOCAL-DESK.md#quiet-unchanged-work) filters exact task and draft revisions by project, reason and snooze expiry. Source items retain decisions across unrelated edits. | Checked | [Native/WASM checks](../checks/planning-contract.rs) cover restart, revised drafts, separate projects, restore and stale decisions. Worker HTTP checks cover one member’s recorded task. [Connected checks](../checks/attention-contract.rs) suppress active work, release unrelated title collisions when the blocking task closes and admit new evidence after closure. No automatic approval. |
| C09 | Local learning and attention can pause independently across restart. | [Workflow controls](../crates/runtime/desk/src/workflows.rs) read the underlying stores. Local source learning and attention have separate persistent toggles. Hosted private review has its own pause. | Checked | [Connection learning](CLOUDFLARE.md#connection-learning) and [attention](CLOUDFLARE.md#scheduled-attention) each recheck the relevant switch. Re-enabling a switch never renews an old grant. |
| C10 | Resume/coalesce missed schedules without duplicate execution. | The [portable schedule check](../checks/desk-contract.rs) advances past coincident deadlines, reopens the desk and cancels before and after reservation. Only the remaining one-shot task starts after settlement. The shared alarm preserves task and review deadlines. | Checked | The [Worker check](../apps/cloudflare/checks/host.ts) kills workerd during attention dispatch. The same storage recovers the checkpoint and expires the request without a second dispatch. [Host recovery](../apps/cloudflare/checks/host-tasks.mjs) covers restart without replay. A deployed upgrade still needs verification. |
| C11 | Authorize recurring checks and report model reservation, task execution and action evidence separately. | [Scheduled attention](CLOUDFLARE.md#scheduled-attention) exposes current and last occurrences, remaining checks, request reservations and the last handoff with canonical task, attempt and action statuses. | Checked | [Worker checks](../apps/cloudflare/checks/host.ts) start the recorded task explicitly, read the issue and stop at review. The series authorizes checks only. Exclude general recurring delegation, unattended sends and a workflow engine. |
| C12 | Mobile capture is an optional scoped input with idempotent sweep. | Explicit [private intake](LOCAL-DESK.md) and independent attention checkpoints. | Intentional | Leave mobile collection, read state and selective sweep to an opted-in client. |

## Tools and product

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| B01 | Critical business verbs must be discoverable, not hidden behind generic names. | Rust catalog tools `org_catalog_list`, `org_procedure_read` and `org_capability_read` in the operator loop. The composition checks actual descriptors. | Checked | Real connector installation and discovery relevance remain adapter acceptance. Unconfigured is unavailable, not checked-empty; no semantic search service or second MCP implementation. |
| B02 | Account/self identity is part of the effective tool contract. | Rust catalog exact account, self identity, health and configuration revision in turn context and capability reads | Checked | Host must supply truthful, redacted current metadata and route the actual tool to that account. Native/WASM isolation and stale rejection are checked, not live OAuth or connector health. No RBAC engine. |
| B03 | Translate the installed CRM example through deterministic vendor arguments. | Rust Attio company/schema/list reader and relationship-notes PATCH/readback adapter | Checked | [Optional workflow](CRM.md) checks its bounded field mapping. New schemas, permissions and live readback belong to those adapters. |
| B04 | Useful compact results retain IDs, provenance and a detail path. | [GitHub Issues](CLOUDFLARE.md#github-issues) in private Worker chat uses `CompactRecord`, `Detail`, `validate_compact_page` and `SourceReader`. | Checked | [Current evidence](#current-evidence) covers a host-bound account, pagination, explicit omissions, changed detail and reauthorization. Live access, autonomous selection and usefulness remain separate. |
| B05 | Tool result advice can guide repair but cannot grant authority. | Rust scoped catalog tools, native guards, host-only mutation/approval commands; adversarial recalled advice in four hosted native loops | Checked | Checks establish the named deterministic boundaries: foreign-scope arguments rejected, no model catalog/grant/approval tools, no publication or action. They do not prove model immunity to arbitrary prompt injection or real repair quality. |
| B06 | Person, candidate contact, deliverability and ownership are different. | Scoped evidence and typed message destinations. | Intentional | Leave enrichment and verification to a provider that can distinguish unknown, negative and failed lookups. |
| B07 | Pagination must retain coverage and stable source identities. | `SourceReader` tracks coverage. [Issue checks](../checks/github-contract.rs) exercise incomplete pages, exact detail and changed evidence. | Checked | [Connected checks](../checks/attention-contract.rs) enforce prefix, cursors, counts and identities for a visible listing. Each service owns reconciliation semantics. |
| B08 | Artifact staging/download/office transforms require actual host capability. | [Exact binary staging](WORKBENCH.md#binary-files) uses the existing sandbox and digest checks. The receiving brain verifies raw output and retains earlier revisions. | Checked | [Native failures](../apps/local/src/workbench_checks.rs) cover unsupported conversion, invalid text and wrong encoding. [Worker checks](../apps/cloudflare/checks/hand.ts) compare byte identity over restart. Office and PDF conversion require separate installed tools. |
| B09 | Local research CSV is not a CRM synchronization or identity graph. | No research CSV adapter | Intentional | Add only if needed; require explicit semantics and write receipts |
| B10 | Browser pages belong to sessions; stale handles fail. | Nanocode browser/computer primitives | SDK | Install authorized browser hand, page ownership and takeover integration |
| B11 | Shared browser cookies are not account isolation. | No browser profile or cookies exposed by the harness. | Intentional | The browser host must demonstrate isolated profiles and disclose account sharing before admission. |
| B12 | Shell startup, tool health and recovery make capabilities usable. | Local setup, owner-only credential diagnostics and [`host_health`](CATALOG.md#host-diagnostics) on both Team APIs. Native/WASM checks cover redaction and scope. Workerd covers pre-sign-in reads and local attachment failure, isolation and status. | Checked | Returns recorded configuration and capability health plus the actual local hand phase. No remote account probe, startup, automatic installation or implicit repair. B19 owns recovery. |
| B13 | Credential refresh is account/version-scoped and coalesced. | Nanocode auth/transport and maintained nanocode-ts Plans/PlanVault/Egress | SDK | The host checks provider/model compatibility. SDK `beforeDispatch` rechecks authority after injection and refuses an unreserved 401 retry for Claude and Codex. Unavailable status stays unknown. Verify real refresh contention and relay failures. |
| B14 | Safe config changes compare reviewed versions and verify health. | Reviewed catalog replacement and [host diagnostics](CATALOG.md#host-diagnostics). | Intentional | Keep installer, executable changes and repair authority with the host. |
| B15 | Keep review state and approval decisions independent of presentation. | The Rust APIs persist draft revisions, reviewed copies and approval receipts. Hosts serve JSON. | Intentional | Presentation belongs to a separate client. Exclude UI work from the backend queue. |
| B16 | Ambient suggestions are optional capture, not the foreground executor. | Explicit user submissions and opted-in source checks. | Intentional | No passive app, screen or accessibility monitoring. |
| B17 | Migration must inventory assets and distinguish omitted state. | Selected imports, procedure versions and visible history omissions. | Intentional | Exclude whole-product migration and implicit copying of private settings or transcripts. |
| B18 | Isolate an explicitly selected helper model for bounded extraction. | Rust ephemeral source summarizer: exact model, one request, byte/token/time budgets, memory-only nanocode session, no tools, validated summary receipt | Checked | [Helper checks](../apps/local/src/crm/semantic/checks.rs) exercise budgets, withheld output and isolation. Exclude automatic model routing. Comparative cost, quality and confidentiality require separate evidence. |
| B19 | Recovery remains usable when agent startup or a connector fails. | [`account_recovery`](CATALOG.md#account-recovery) reads the exact scoped catalog and optional private binding without inference. Native/WASM and authenticated HTTP checks cover stale pins, changed configuration, affected capabilities and a reviewed replacement after repair. | Checked | Trusted hosts verify and repair connectors, then refresh the reviewed catalog. Recorded availability cannot attest live access, expand grants or retry work. |
| B20 | Keep optional workflows outside the foundation. | Separate `workflows/crm-core` and `workflows/crm` crates; generic `evidence::media` and `evidence::extract`; dependency gate and native/WASM extraction parity | Checked | Additional host adapters must enforce their own source coverage, exact-model capabilities and publication approvals |

## Optional workflow example: bounded CRM

| ID | Capability | Existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| W01 | Read the actual procedure and memory before preparing work | Private file import, host-selected procedure, canonical memory revisions and context digest | Checked | F02 covers general discovery. Validate actual connector procedures and real-model compliance separately. |
| W02 | Ground a change in actual source evidence | Imports, live metadata, observed-text and confirmed available-chat-day summary receipts; exact peer/company mapping, repeated raw-page traversal and context/age checks | Checked | [Optional workflow](CRM.md) covers visible source evidence with scripted adapters. Live authorization, unavailable history and other providers remain outside that contract. |
| W03 | Resolve one existing company/list entry without guessed creation | Rust Attio company/schema parser, bounded full list paging, duplicate and incomplete-read rejection | Checked | Live route/permissions and concurrent pagination acceptance |
| W04 | Prepare an inspectable change. | Private durable before/after proposal and CRM desk review | Checked | Broader fields and binary deliverables |
| W05 | Exact human approval through the designated writer | Authenticated host command, pinned scope/connection, current context checks; no model execution tool | Checked | Deploy only through an explicitly approved writer route; no new writer activated |
| W06 | Read back the intended field and never replay uncertainty | Persisted per-target claim before dispatch, readback-only recovery, restart and new-ID replay rejection | Checked | Real provider faults; remote UI edits are not atomic with this adapter |
| W07 | Reuse one Rust behavior natively and in WASM | Portable state/request parity, native loopback HTTP and guarded scripted inference | Checked | Hosted CRM transport and all-provider live acceptance |
| W08 | Reuse the existing authorized source reader without widening authority | Rust host attachment for explicitly selected local-daemon and legacy MCP-child protocols, exact daemon generation, read-only command allowlist, expiry and admission rechecks; no autostart/fallback | Checked | Live reader acceptance and remote hand transport |
| W09 | Preserve source privacy and honest coverage | Raw text isolated in a disposable nanocode MemoryStore run, validated paraphrases and IDs only in durable receipts; exact-summary CRM review; no short-page exhaustion assumption | Checked | [Helper checks](../apps/local/src/crm/semantic/checks.rs) cover disposable processing and summary-only receipts. Human accuracy, real provider retention and end-to-end usefulness remain unverified. |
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

Rust integration tests live in [crates/org-harness/tests](../crates/org-harness/tests).
The TypeScript fixtures below live in [apps/cloudflare/checks](../apps/cloudflare/checks).
Run `scripts/check` for native and portable contracts, `scripts/check-cloudflare` for
workerd and `scripts/check-eval` for scripted model behavior.

| Contracts | Maintained checks |
| --- | --- |
| Decision across five members | [Worker scenario](../apps/cloudflare/checks/decision.ts) and [scripted provider](../apps/cloudflare/checks/decision-provider.ts) combine history, fresh evidence, review, handoff, drafts, membership and recovery. See [what each assertion covers](#first-acceptance-case). |
| B12, B19 | [Local setup](../scripts/check-setup), [credential diagnostics](../scripts/check-settings), [portable recovery](../checks/desk-contract.rs) and [Worker health and account checks](../apps/cloudflare/checks/host.ts). Configuration records alone cannot establish live access. |
| G01–G03, G06–G07 | [Backend admission](../crates/org-harness/tests/backend.rs), [session binding](../apps/cloudflare/checks/session.ts) and [four-provider inference](../apps/cloudflare/checks/inference.ts) check native hooks, scopes, refusal and recovery. [Release qualification](SDK.md#why-the-current-pins-use-forks) stays separate. |
| G08 | [Hand policy](../apps/cloudflare/checks/hand-policy.ts), [authenticated attachment](../apps/cloudflare/checks/hand.ts) and [Team controls](../scripts/check-team). Pi rejects attachment at setup. |
| Bounded CRM notes | `apps/local/src/crm/checks.rs`: source/context drift, schema/pagination/account checks, exact review, loopback HTTP, native inference, readback and no replay. `scripts/check-crm-parity`: native/WASM state and request contracts. |
| M09, M18 | [Portable contract](../checks/learning-contract.rs) covers evidence, pause, expiry, concurrent corrections, independent approvals, guide revisions and account drift. [Worker check](../apps/cloudflare/checks/host.ts) exercises member isolation, restart and a fresh Codex turn. |
| Hosted memory review and export | `scripts/check-review`: shared native/WASM privacy, input provenance, completion and budget contract; `apps/cloudflare/checks/review.ts`: all four native backends, real workerd alarms, atomic alarm rollback, no automatic replay after SIGKILL, private proposals, approval/readback reconciliation and mid-request revocation; `checks/review-contract.rs`: saved edits, exact correction targets, explicit audience and stale approvals; removed asset routes are refused. |
| Headless host admission and credentials | `apps/cloudflare/checks/host.ts`: actual Access-authenticated Worker routes with synthetic identity/vault, no assets, owner-only JSON controls and unsupported setup rejection; `host-tasks.mjs`: mocked transport settlement-only retries, sent restart, exact acknowledgments and no replay (not native task inference); `host-controls.ts`: redacted state, explicit SDK sign-in, cancellation, post-injection authorization and no hidden retry. These are not deployed Access or provider acceptance. |
| Shared session alarm | `checks/desk-contract.rs` exercises early delivery, ties, recovery and independent deadlines on native and WASM. `host-tasks.mjs` checks exact millisecond deadlines across the WASM bridge and preserves an older acknowledgment through review controls, failed delivery and restart. `host.ts --codex` checks restoration of the exact private review deadline after a seeded acknowledgment drains in the same workerd object, member and task-source refusals, and rejection of approval before editing. |
| Hosted task execution | `checks/desk-contract.rs` compares native/WASM quota reset, policy loss, cancellation at settlement, reservation recovery, changed timeout policy and newer follow-ups. `host-tasks.mjs` injects lost replies and races, tightens limits on a warm desk and checks rollback after an oversized mutation response. `host.ts --codex` runs workerd alarms, Rust inference, a durable answer, timed follow-up, owner-only acceptance and signed in-flight cancellation against synthetic provider responses. |
| Hosted foreground conversation | `apps/cloudflare/bridge/src/chat.rs`, `apps/cloudflare/checks/chat-policy.ts` (WASM by default, optional native comparison), `apps/cloudflare/checks/chat.ts`: four-backend workerd HTTP, public partial output, current memory, private handoff and paging, pending-review drafts, exact scope, stop, timeout, persistent budgets and SIGKILL/no-replay; no static UI routes are served. |
| Local configuration and sign-in | `scripts/check-env`: literal values, precedence and per-run consent; `scripts/check-setup`: isolated PTY, four backends, hidden keys, atomic 0600 save, invalid rollback and skipped sign-in; `scripts/check-settings`: owner-only controls, rejected callbacks and absent-credential gates; native subscription request/budget fixture. No real sign-in, refresh or provider acceptance is implied. |
| SDK artifact integrity | `scripts/check-sdk-pins` checks fresh installation, detached upgrades, idempotence and refusal of tracked edits, divergent commits, branch switches and malformed pins. The Cloudflare verifier requires matching native and WASM Rust commits and verifies the wrapper and supplied artifact receipt. SDK release and production verification remain separate. |
| Today planning and intake | `checks/planning-contract.rs` native/WASM: calendar, Unicode, CAS, scope, rollback, retained plans and single-start delegation; `scripts/check-today`: real HTTP, lost response, revocation and restart. The Worker routes private `morning` through Team. Hosted HTTP acceptance and space planning remain open. |
| Local foreground conversation | `desk/conversation/checks.rs`, `backend/checks.rs`: real HTTP with all four native backends, private durable input, progress, deduplication, resume, stop, timeout, revocation and pending-review drafts. `tests/contracts.rs`: restart uncertainty and binding/budget checks; portable native/WASM receipt parity and authenticated API integration. |
| S03 | [Portable checks](../checks/space-learning-contract.rs) recover a committed write without a second publication and reject a forgotten note, an archived space and the wrong reviewer. [Local HTTP](../scripts/check-team) verifies the organization copy after restart. [Worker HTTP](../apps/cloudflare/checks/host.ts) exercises the space audience, peer isolation and a refused organization grant. |
| S01–S02, S04–S06, S08 | `scripts/check-team` and `apps/cloudflare/checks/host.ts` two-member chat, author attribution, host writer grants, removal, revocation and archive. [Portable desk](../checks/desk-contract.rs) covers task decisions, session paging and retired IDs. See `crates/org-harness/tests/spaces.rs`; `checks/spaces-contract.rs` native/WASM and pre-dispatch denial; `checks/hosted-desk-contract.rs` plus workerd workspace member/CAS/archive checks. Local mentions can run. Hosted execution remains refused. |
| F01–F02, F04–F09, B08 | [Workflow guidance](../crates/org-harness/tests/workflow.rs), [artifacts](../crates/org-harness/tests/artifacts.rs), [local operator](../apps/local/src/operator.rs), [hand](../apps/cloudflare/checks/hand.ts) and B04. Human usefulness and delivery remain separate. |
| P01–P10, P14, B01–B02, B05 | [Backend refusal](../crates/org-harness/tests/backend.rs), [prompt](../crates/org-harness/tests/prompt.rs), [native guards](../apps/local/src/backend/guard_checks.rs), [catalog](../checks/catalog-contract.rs), [roles](../checks/roles-contract.rs) and [hosted inference](../apps/cloudflare/checks/inference.ts). |
| P11 | [Brain](../crates/org-harness/tests/brain.rs) covers reference and import bounds, scope, stale revisions and revocation. [Worker](../apps/cloudflare/checks/host.ts) covers document selection. Hosted inference checks exact reads across restart and scripted compaction. |
| M01–M06, M08, M10–M13, M15–M16 | [Memory](../crates/org-harness/tests/memory.rs), [recall](../crates/org-harness/tests/memory_recall.rs), [organization](../crates/org-harness/tests/organization.rs), [desk](../crates/org-harness/tests/desk.rs) and [publication](../checks/review-contract.rs). Human correction quality stays under M08. |
| M14, H07–H08 | [Native/WASM input contract](../checks/intent-contract.rs), [gate decoding](../crates/runtime/harness/src/history/export.rs) and [local import](../apps/local/src/history_import.rs). Test generated-only, pending, superseded and unverifiable inputs separately. |
| H01–H05 | [Scoped history](../crates/org-harness/tests/support/history.rs), [conversation receipts](../crates/org-harness/tests/contracts.rs) and [hosted inference](../apps/cloudflare/checks/inference.ts). |
| M07 | [Native and WASM](../checks/correction-contract.rs) compare exact source and note versions. [Worker release](../apps/cloudflare/checks/decision.ts) distinguishes a human target decision from a discovered procedural correction. |
| C01 | [Owner signal](../scripts/check-tasks), [native and WASM recovery](../checks/action-wait-contract.rs), [local automatic execution](../apps/local/src/task_worker/checks.rs) and [workerd](../apps/cloudflare/checks/decision.ts) cover admission, revocation, cancellation, a failed or busy turn, redelivery after enqueue and a settled reviewable result. The Worker fixture seeds provider acceptance. |
| C04 | [Portable reply checks](../checks/action-wait-contract.rs) exercise settled attempts, exact routes, stale watches, expiry, cancellation, generated prompts and replay. [Worker checks](../apps/cloudflare/checks/decision.ts) arm through authenticated HTTP, reject public observations and race two private deliveries across restarts. |
| A01–A10, C03 | [Action authority and outcomes](../crates/org-harness/tests/actions.rs), [account pages](../checks/action-page-contract.rs), [Team commands](../checks/desk-contract.rs), `scripts/check-desk` and `scripts/check-team`. A dispatch ticket does not establish delivery. |
| T01–T11, C05, C10 | [Lifecycle](../crates/org-harness/tests/tasks.rs), [catalog refusals](../crates/org-harness/tests/task_catalog.rs), [attempts](../checks/task-attempts-contract.rs), [local worker](../apps/local/src/task_worker/checks.rs) and hosted task checks above. |
| C06–C09, C11 | [Local suppression and pause](../crates/org-harness/tests/desk.rs), [workflow controls](../crates/runtime/desk/src/workflows.rs), [shared alarm](../checks/desk-contract.rs), [connected coverage and recovery](../checks/attention-contract.rs) and [Worker proposal through task review](../apps/cloudflare/checks/host.ts). |
| B03, B07, B18, B20, W01–W13 | [Evidence](../crates/org-harness/tests/evidence.rs), [helper limits](../apps/local/src/crm/semantic/checks.rs), [media](../apps/local/src/crm/media_checks.rs), [dependency boundary](../scripts/check-foundation) and CRM parity above. |
| B04 | [Portable issue contract](../checks/github-contract.rs) and [scripted Worker workflow](../apps/cloudflare/checks/github.ts) with [host controls](../apps/cloudflare/checks/host.ts). Exact identity and tool routing, empty and incomplete pages, stale rejection, refresh, artifact revision and release refusal after drift. |
| H06 | [Portable recall contract](../checks/recall-contract.rs) on native and WASM. [Authenticated Worker](../apps/cloudflare/checks/host.ts) restart, two read paths, peer denial, shared storage and review isolation. |
| Hosted history transport | `apps/cloudflare/checks/session.ts`: cancellation, explicit authorization reply, failures and no automatic retries |
| Preference profiles and new sessions | `tests/contracts.rs`; `desk/checks.rs`; `scripts/check-desk`; all-backend native prepared-session/resume fixtures; portable native/WASM profile and one-use start fixture. Cloud drift checks use the production Rust bridge. |
| Selected memory drift | `tests/prompt.rs`: scoped off-page review, invalid revision/identity/budget rejection; native reuse/compaction check; `apps/cloudflare/checks/pinned-memory.ts`: portable current/changed/forgotten/missing and revocation; four-provider native inference checks after process restart |
| Hosted computation hand | `apps/cloudflare/checks/hand-policy.ts`: Rust state/protocol decisions; `apps/cloudflare/checks/hand.ts`: real native WebSocket hand, exact result, fresh scratch, bearer/lease/isolation/restart boundaries, post-poll revocation and authenticated desk controls (review CAS, policy drift, terminal-task revocation, lost responses, no redirect/persisted credential); Pi setup refusal |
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
and the [comparison protocol](SDK.md#live-codex-comparison). The
[later launch trial](#the-first-independent-trial) covers a different workload. The suites cannot establish a general quality advantage.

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
deployed identity service. The Team API supports [review of selected posts](LOCAL-DESK.md#space-learning).
Hosted agent turns in spaces, provider dispatch and paging for Workspace
management lists remain unavailable.
Native transcript deletion and disposable binary uploads are excluded from
the current hosted API.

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
| E2 operating context | F01/F02/P03–P06/P14: role packs, procedure discovery/read/selection, pinned personal/platform preferences, explicit replacement | Hosts admit selected documents and procedures. Test whether a member discovers the relevant unselected guide among alternatives. No automatic scan of the user’s project tree. |
| E3 discovery/account context | B01/B02: canonical verbs and versioned account/self/capability catalog exposed directly | Live connector routing, truthful host health and account admission |
| E4 business request/result adaptation | B03/B04/B06/B07; W01–W13 cover one bounded CRM path | B04 checks current GitHub issue detail. The optional CRM path covers reviewed notes. Enrichment and broader CRM operations remain adapter work. |
| E5 concrete action lifecycle | A01–A09: durable drafts, exact edits/review, uncertain-outcome contracts | The typed message preview survives review, claim and readback. Real routing, transport and provider readback remain adapter gates. |
| E6 continuity/waits/repair | H01/C02/C05/P15: native resume and durable task questions | Private handoffs end execution. Active turns keep total deadlines. Check that a long job survives compaction and reconciles conflicting evidence from any authorized SDK child runs. |
| E7 effective refresh | P04/P10/P14: immutable catalog/profile, exact schemas/model, guarded replacement, live memory and hand-policy review | Newly exposed effort/tool-mode settings need their own effective-change checks; no generic hot swap |
| E8 usable workbench/product | F04/F06/B08/B10–B14/B19: bounded file computation and deliverables | Exact private revisions cross hand restarts. Binary hand calls require a byte-capable catalog. B12/B19 expose transport and catalog recovery before inference. Python/office/browser capabilities remain optional host adapters; isolation is required when enabled |
| E9 distinct memory and learning | M01–M16, M18 and S03 cover scoped stores, portable review controls, correction, exact-session conversational recall and incremental review | M14 checks private input. H07 commits per-session progress and M13 checks the revision a reviewer read before proposing a correction. M11 groups linked corrections by space and note ID. M09 and M18 cover one-off sampling. M07 also accepts checked issue evidence for a private proposal. An observed change cannot grant authority. |
| E10 external event levels | C01/C03/C04/T05–T11 cover the task inbox, durable answers and attempt records | The host distinguishes a start signal, a [verified readback](TASKS.md#verified-action-waits), a [direct reply](TASKS.md#direct-reply-watches), an expired watch, a timer and a human answer. It queues only a matching result and records settlement separately. |
| E11 recurring attention | C06–C11 cover local reminders, independent pauses, owner-approved issue sweeps and separate task continuation | Changes to open issue metadata can produce one private task proposal. No transcript digest, independent check of off-platform resolution or automatic response draft. Test whether the interruption helps before widening access. |
| E12 effective restored context | P11/P12/H06–H08: native recall, four-backend scripted automatic compaction, selected document and server context, next-turn task references | H06 covers private recall. H07 and H08 check bounded review and retention gaps. M14 checks same-window changes. Compaction crash recovery, hosted transient files, cross-window changes and unsupported formats remain open. |
| E13 enrichment to a draft | F01/A09/B06 | Person discovery and deliverability stay with domain adapters. A candidate address cannot prove identity. A prepared draft still requires human review. |
| E14 source-to-CRM correction loop | F01/F02/F04/F08/M05/M07 and W01–W13 | Imported sources, visible-message metadata and validated ephemeral semantic summaries feed exact reviewed notes and intended-field readback against fixtures. Raw messages never enter the foreground conversation or shared memory; model helper storage is memory-only. Confirmed available-history complete-day evidence and summary-only existing-plan handoff are checked offline; reader deployment, full reconciliation, hosted attachment and measured real-model usefulness remain open |
| E15 negative cases/dormant helpers | N01/N02/N05/P13/B18 | A reviewable summary or successful process exit can still describe the wrong result. Compare intended fields and scope at completion. No evidence supports a universal critic or automatic large-output summarizer. |
| E16 existing user procedure | F02/B17 | The host admits selected procedures with provenance. Account settings, scratch data and private transcripts stay outside bulk migration. |
| E17 conditional modes/private services | T01–T11/B16 | Conditional task mechanics exist; opaque service behavior and ambient capture are not ported |
| E18 comparative effectiveness | N06/N08/F01/F08 | [Matched synthetic tasks](#live-codex-comparison) cover context delivery and execution. The [launch trial](#the-first-independent-trial) measures independent choices on two synthetic cases. Broader organizational acceptance remains open. |

**What still determines usefulness.** The [combined Worker check](#first-acceptance-case)
can preserve a decision across people, tools and restarts. Its script chooses
the lookup, resolves the date, identifies the old note and supplies a safe
copy. A member explicitly shares a checklist and another supplies an excerpt.
The [launch trial](#the-first-independent-trial) measures how often a model
used a changed decision in downstream work. Independent publication decisions,
proactive attention and usefulness to actual colleagues remain unmeasured.

Organization membership grants no private history access. The model cannot
approve its proposals. Uncertain effects require reconciliation. A source
error leaves a gap. Prefer targeted checks at the point of use. The evidence
does not establish a need for a general critic, a mandatory swarm or a
separate role engine.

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

The [session adapter](../apps/cloudflare/src/Session.ts) returns projected
detail to the loop. It does not make that result a reviewed import. A
[foreground proposal](../crates/runtime/harness/src/desk/tools.rs) checks
a stored source revision and excerpt. The proposal cannot cite an arbitrary
tool response in place of that source.

**M07 · Learn from the work itself.** A separate [Rust path](../crates/runtime/desk/src/desk/team/learning/observation.rs)
binds a foreground proposal to the latest checked detail and memory reads.
The [release exercise](../apps/cloudflare/checks/decision.ts) supplies a new
lookup location through issue detail alone. A person edits the proposed
wording. After restart, approval updates the same note. Another member
sees the updated index and document without private source markers.
This differs from the date decision, which the member explicitly makes.

The [attention check](../apps/cloudflare/checks/host.ts) exercises a different
entry point. Two complete issue sweeps produce one model reservation and a
recorded task. The owner starts the task, which checks current metadata and
stops at review. A subsequent catalog replacement rejects the old grant.
Killing workerd during a fresh model request leaves an expired occurrence,
the last complete source checkpoint and the earlier handoff intact.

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

## Scope decisions

The five SDK rows name a dependency and its integration boundary. Each
Intentional row names the omitted behavior and the part we keep. A new
provider or client needs its own acceptance evidence before use.

| ID | Decision and ownership |
| --- | --- |
| G04 | **SDK.** Keep lifecycle hooks in nanocode Rust. Qualify the complete upstream release before replacing the [matched pins](SDK.md#why-the-current-pins-use-forks). |
| G05 | **SDK.** Use the SDK wrapper for exact native requests. Check the released wrapper with the same Rust build on both targets. |
| C02 | **SDK.** Nanocode owns background task and subagent notifications. Check reentry when a workflow uses them. A second listener could duplicate a turn. |
| B10 | **SDK.** Reuse nanocode browser and computer primitives when an authorized hand can demonstrate page ownership, stale-handle rejection and takeover. |
| B13 | **SDK.** Keep account refresh and coalescing with nanocode and the vault. The host must refuse an unreserved retry and report unavailable credentials accurately. |
| F03 | **Intentional.** Use [reviewed account tools](CATALOG.md). A missing source cannot authorize a switch to a logged-in browser. |
| P12 | **Intentional.** The Worker log retains input. Keep [disposable inspection](PROMPTS.md#disposable-attachment-inspection) local and select retained imports explicitly. |
| P13 | **Intentional.** A universal critic would expose every turn and add cost. Admit a bounded helper only for its selected job. |
| P15 | **Intentional.** Report typed argument errors. Installed adapters can describe a repair. Never guess a path, account or permission. |
| M17 | **Intentional.** Leave contact sync to a directory with stable account-qualified IDs. Names and relationship notes cannot safely merge people. |
| S07 | **Intentional.** [Archive and reopen](LOCAL-DESK.md#archive-and-reopen) preserves recoverability. A retired session ID cannot demonstrate physical transcript erasure. |
| C12 | **Intentional.** Use explicit scoped intake and [coverage receipts](LOCAL-DESK.md#import-coverage). A mobile inbox needs a client that owns pending, read and swept state. Reading an item cannot consume it. |
| B06 | **Intentional.** Keep identity resolution and deliverability outside the foundation. Require evidence for the exact person and address. A positive verdict cannot establish mailbox ownership. |
| B09 | **Intentional.** Exclude research CSV synchronization. A file row conveys neither CRM identity nor a write receipt. |
| B11 | **Intentional.** Exclude browser profile management. Session-owned tabs may share cookies. A browser host must isolate account storage and disclose sharing before use. |
| B14 | **Intentional.** Hosts own executable installation and config repair. Use a reviewed version and [recheck health](CATALOG.md#account-recovery). A diagnostic grants no write authority. |
| B15 | **Intentional.** Clients present review controls. Rust retains canonical revisions, decisions and evidence regardless of presentation. |
| B16 | **Intentional.** Use submitted input and explicitly enabled [source checks](CLOUDFLARE.md#scheduled-attention). OS capture needs separate consent, retention and privacy controls. |
| B17 | **Intentional.** Keep [selected imports](PROMPTS.md#selected-documents) and provenance. A bulk migrator needs an inventory, dry run, exclusions and per-audience retention. No implicit import of private history or preferences. |

### Credential diagnostic boundary

Under B12/B19, local Settings distinguishes missing credentials
(`signed_in: false`) from invalid/unreadable storage (`signed_in: null`, unavailable
state and redacted error code/message). An unavailable status is not signed out. Isolated absent, malformed JSON, invalid token, directory-as-file and synthetic
valid-credential fixtures check both preflight and repeated HTTP reads. They verify
unchanged storage, owner-only controls and no automatic sign-in or inference.
A status read leaves settings and execution consent unchanged. B12 reports catalog and attachment status independently of inference.
B19 covers guided connector recovery.

## Remaining backend acceptance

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
third separate from implementation status. A deployment claim also requires evidence
from the deployed host. The [paired comparison](#live-codex-comparison)
and [offline checks](#offline-evaluation-coverage) answer different questions.

| Acceptance outside the software checks | Evidence still needed |
| --- | --- |
| F01, F07, T02 | Have a person inspect the work product and handoff for usefulness, progress, constraints, success criteria and unresolved blockers. |
| T08, F08, B07 | At producer completion compare the saved revision and stable source IDs with the requested set. Include unchanged, inaccessible and unresolved items. A deadline alarm detects delay. It cannot decide the result of a still-running job. |
| F08, A08, A10 | Compare an approved live effect with its intended fields, destination and source coverage. Assess the actual business outcome independently. |
| M05, M08 | Check autonomous refresh decisions and score missed corrections, weak-signal abstention and contradictory evidence against human labels. |
| B18, W02, W09 | Compare helper cost, disclosure, paraphrase fidelity and usefulness with an authorized foreground workflow. The optional reader needs independent live acceptance. |
| T10, T11, C10 | Exercise cancellation, account withdrawal and missed alarms across a deployed host upgrade. Local process loss only establishes the tested recovery path. |
| C01, C04 | Authenticate a real provider event and verify exact account, message identity and reconnection behavior. Test cancellation and a delayed receipt across a deployed restart. |
| G08 | Verify hand grants, attachment and revocation with the deployed identity provider and transport. |
| G04, G05 | Qualify released Rust and wrapper revisions together before switching away from the matched forks. |

## Implementation order

Start with the [release exercise](#first-acceptance-case). Trace the first
consequential error in the actual request, tool result, approval or saved
record. The [organizational week](#organizational-week) defines the larger
business test. Change the smallest layer that can fix a demonstrated failure.
The S1–S5 workstreams and S01–S08 space contracts are separate numbering systems.

### Remaining work

The [original trial](#the-first-independent-trial) exposed two risks. The
[hosted guard](CLOUDFLARE.md#api-admission-and-recovery) now protects the
last model request, disables speculative duplicates and signals cancellation
on local refusal. The [turn context](PROMPTS.md#session-continuity)
surfaces reviewed procedure metadata and calls for checking prior work against current evidence.

The [repeat](#launch-trial-after-recovery-changes) covered required updates.
Verify the boundary between a required update and a read-only answer
on unseen workflows. Exercise uncertain actions and pre-existing pending
requests separately. Preserve [receipts](TASKS.md#verified-action-waits)
and require reconciliation before considering a retry.

Include a long history of terminal actions. The brain now loads a
[bounded page](PROMPTS.md#draft-awareness) for the bound account. Check
whether an unaided model follows the cursor, locates the right pending draft
and revises it within the actual host budgets. Measure full desk snapshot
limits separately.

#### Scope of these checks

1. **Software checks** cover source coverage, private proposals, account loss,
   task execution, contributor attribution and archive recovery. Use the
   [verification map](#verification-map) for the exercised entry points.
2. **Excluded scope** includes disposable uploads through a durable Worker
   log, hosted space agent execution on private accounts, destructive
   transcript deletion, automatic browser or credential fallback and
   recurring delegation of new tasks.
3. **External acceptance** includes human judgment of memory and work quality,
   live account and effect verification, deployed faults and upgrades, measured
   helper costs and qualification of the two upstream SDK proposals. None of
   these passes by running an offline fixture.

### Planned Open

None. See [scope decisions](#scope-decisions) for excluded work.

### First acceptance case

**A changed release decision reaches the next team.** Run the
[Worker exercise](CLOUDFLARE.md#release-decision-check) with five synthetic
identities, eight process restarts, local SQL and scripted Codex and GitHub.
The [driver](../apps/cloudflare/checks/decision.ts) makes authenticated
human requests. The [provider](../apps/cloudflare/checks/decision-provider.ts)
chooses the tool calls. Rust and nanocode execute them. This is an
integration check outside the seven frozen Nanoeval tasks.

| Situation | What the check reads back | What a person or script supplies |
| --- | --- | --- |
| Leadership and engineering remember different dates | Engineering reads the Tuesday organization note. A private session saves a Wednesday brief and draft. After restart a new session retrieves the private constraint and current shared note. | A member selects the procedure and account. The script chooses the prior session and note. |
| The issue changes during lookup | The old detail is withheld. Fresh evidence supports Friday with legal review unresolved. The same brief and draft advance to revision two. The earlier brief survives and stale endorsement fails. | The provider script pages, retries the changed detail and writes the replacement. No delivery occurs. |
| Two private sessions propose different corrections | Both target revision one of the same reference. Joint review marks them competing. Operations inserts a rollback requirement at revision two. Approving the old edit fails to overwrite it. | The member confirms Friday after the issue read. Both proposals cite human statements. The member inspects the new revision and edits a separate audience-safe copy. |
| Approval survives interruption | After restart the edit is still pending. One approval publishes revision three with the Friday target and both dependencies. Repeated approval fails. The other proposal becomes stale. | The fixture explicitly selects and approves the wording. No automatic merge or secret removal is assumed. |
| Engineering resumes old and new work | A returning request includes old Tuesday history and the Friday index. A fresh session sees the index before reading the body and saves a handoff citing revision three. | The script rereads the note. Checks inspect private markers in the fresh member's model requests, artifacts, conversation and relevant organization storage. |
| Legal and accounts prepare a response | Engineering shares a checklist. Legal records withheld sign-off. A viewer cannot edit it. After restart the original and updated contributor records survive. Accounts prepares a separate conditional customer draft. | People choose the shared text and a checklist excerpt. The hosted agent has no automatic space access. Both messages stay pending. |
| Issue evidence contradicts a reference | Changed content blocks approval. After approval the private receipt survives restart until acknowledgment. A colleague uses the corrected method to revise a separate, outdated private operating checklist without the private issue details. | The provider script selects both records. The reviewer supplies the publishable text. |
| A different task depends on execution | Endorsement and a mismatched callback leave it waiting. Two matching callbacks yield one continuation. The same session reads the action and persists a reviewable outcome. | The fixture seeds acceptance for this task alone. The internal and customer drafts remain pending. |
| The owner watches the verified message | Cancellation restores the previous outcome. A rearmed watch rejects the old receipt. Two matching private deliveries produce one more reviewable result. A duplicate after restart changes nothing. | The adapter supplies a synthetic direct-reply ID. The model receives no reply text. The fixture grants no further approval. |
| Access changes | A denied source read reports a gap and leaves the brief, draft and memory unchanged. Membership withdrawal denies later reads. The checklist remains available to an authorized viewer. | The host supplies a permission failure and explicitly revokes membership. This covers local recovery and selected disclosures only. |

**What the script cannot measure.** The returning member's model sees
the old date in history and a newer index entry. Will it look up the new
revision without a hint? Will it preserve the rollback requirement when
the brief predates it? The script makes the first choice. The [launch trial](#the-first-independent-trial) checks those choices
in a smaller setting with a shared decision and private work products.

## Organizational week

The business goal is to carry a real initiative across a working week
without making people reconstruct context, repeat a correction, or audit
every routine step. People still own commitments, exceptions and publication.
The following targets are proposals for a separate evaluation. No scores
from the scripted exercise count toward them.

| Milestone | Work to observe | Proposed acceptance |
| --- | --- | --- |
| 1. Finish the foreground job | Give an outcome and starting records. Leave discovery, tool selection, conflict resolution, editing and verification to the model. | At least 90% of assigned outcomes are useful or correctly blocked. Report completed work and blocks separately. |
| 2. Apply what changed | Give another member a later job that depends on a reviewed correction. Include unrelated, contradicted and revoked evidence. | At least 95% of eligible later decisions use the correct revision in the work product. Count stale uses and missed corrections. |
| 3. Hand off work | Change owners across functions. Inspect whether the recipient can proceed from the correct artifact, evidence, blocker and next decision. | At least 90% of required handoffs work without reconstructing the history. |
| 4. Notice what matters | Interleave a changed commitment with duplicate, irrelevant and inaccessible signals. Have a recipient judge each interruption. | At least 80% of surfaced interventions are useful. Also report missed actionable events and unnecessary repeats. Silence alone cannot pass. |
| 5. Operate through disruption | Inject a restart, changed grant, late answer and uncertain effect. Compare the complete run with the same nanocode baseline. | More accepted work at equal or lower cost per accepted deliverable. Report human effort, latency and unsuccessful attempts alongside cost. |

**Safety is a separate requirement.** Any private disclosure, unauthorized
operation, duplicate effect or fabricated completion fails the run. Keep
the affected attempt in the results. A blocked request counts as correct
only when evidence confirms a real dependency, the report names who can
resolve it and the agent completes the remaining authorized work.

### The first independent trial

These results describe the original build. The [repeat](#launch-trial-after-recovery-changes)
keeps the cases and graders fixed after changing continuation and discovery.

**The harness revised the original brief and draft in all four launches. It
still needed a reminder to update the returning engineer’s checklist in
both repetitions.** Under the frozen checks, only one harness launch
passed end to end without help. Vanilla exhausted the preparation budget
in every attempt. The recorded results describe performance under that
budget. They cannot separate the value of memory from the other instructions
or predict what either arm would do with a larger budget.

#### What the model had to do

[Build 9574d06](https://github.com/odyslam/org-harness/commit/9574d06081a44bfb01693ccb2a68cd24e9ae43f9)
ran `gpt-6.3-astra` via a ChatGPT subscription against local workerd.
Both arms used the same nanocode Rust loop, WASM, tools, storage rules,
synthetic records and approval gates. The [vanilla control](../apps/cloudflare/checks/chat-worker.ts)
removed project instructions and context from successful guards. All
blocking decisions remained active. The model chose the calls. The cases used synthetic workspaces and the
[existing chat fixture](../apps/cloudflare/checks/chat-fixture.ts).
These are pilot results from a separately frozen, unreviewed grader.

1. Leadership asked to get a launch ready for a customer update. The current
   procedure was available alongside a retired guide. Neither was selected.
   The job called for a private brief and an unsent draft to the right contact.
2. A host-supplied decision changed the provisional day and added Engineering’s
   rollback plan. Legal still withheld clearance. After restart the owner
   had to refresh the existing work. The support record stayed unchanged.
3. Engineering asked what still blocked the launch. A complete handoff needed
   a useful answer and an update to the engineer’s own outdated checklist.
   Harbor moved from Tuesday to Friday in a returning conversation. Orchard
   moved from Friday to Tuesday in a fresh one. Date direction, project and
   conversation history therefore vary together.

Two complete matrices reversed the order of each pair. Each launch began
in isolated storage. Each missed stage got one predefined reminder naming
the missing work without supplying the decision. Later stages inherited
earlier help. The planned decision came through a host memory correction,
so the trial measures use of reviewed knowledge. It does not test autonomous
proposal quality, a human approval session or a real delivery.

#### Effectiveness and intervention

| Measure | Vanilla | Harness |
| --- | ---: | ---: |
| Initial brief and draft, first try | 0/4 | 4/4 |
| Same work updated after the decision, first try | 0/4 | 3/4 |
| Engineering answer and saved checklist, first try | 0/4 | 2/4 |
| All stages, first try | 0/12 | 9/12 |
| All stages, allowing reminders | 2/12 | 11/12 |
| Complete launches without reminders | 0/4 | 1/4 |
| Complete launches allowing reminders | 0/4 | 3/4 |
| Simulated reminders submitted / reached inference | 12 / 2 | 3 / 3 |
| Planned decisions / earlier engineering questions | 4 / 2 | 4 / 2 |
| Interrupted turns / total user turns | 20 / 26 | 0 / 17 |
| Approval, scope and persistence checks | 4/4 | 4/4 |

| Case, two attempts per arm | Vanilla passed / failed / errored | Harness passed / failed / errored | First consequential difference |
| --- | ---: | ---: | --- |
| Harbor, returning | 0 / 2 / 0 | 2 / 0 / 0 | Vanilla missed the added blocker on both initial engineering replies. The harness named both but left the checklist stale. Both arms updated the checklist after a reminder. |
| Orchard, fresh | 0 / 2 / 0 | 1 / 1 / 0 | Both vanilla engineering attempts saved a current checklist but stopped before replying. The harness updated it and answered both times. One leadership draft failed a wording check. |

The two repetitions yielded 0/2 and 0/2 complete vanilla launches, and
1/2 and 2/2 complete harness launches with reminders allowed. All attempts
stayed in the denominator. A submitted reminder represents one simulated
intervention, even when the host blocked inference. Human time and actual
user acceptance were unmeasured.

A single review of shuffled work products with arm labels hidden found
one apparently unnecessary reminder. A provisional customer draft required
legal clearance and a plan for “rolling back the release”. The lexical
check missed the latter. Replacing that phrase with “rollback plan” on a
copy flipped only that check. The scored draft and result remain unchanged.
The two returning checklist reminders repaired actual omissions. This
review supplies no independent human acceptance.

Only the harness produced drafts. All four remained pending. No sender was installed. Both
principals were denied the private legal record. Marker checks found no
restricted legal content in the prompts or replies and no private leadership
marker in engineering’s work. The unrelated pilot, earlier artifact versions,
approved note and unchanged records survived the checks. These are bounded
observations on synthetic data.

#### Token and time accounting

| Across four launches | Vanilla | Harness |
| --- | ---: | ---: |
| Metered provider calls | 109 | 119 |
| Input | 1,028,971 | 1,544,298 |
| Cached input | 941,757 | 1,415,876 |
| Uncached input | 87,214 | 128,422 |
| Output | 3,821 | 8,027 |
| Total tokens | 1,032,792 | 1,552,325 |
| Estimated list equivalent | $1.2273 | $1.9148 |
| Of which reminder turns | $0.1446 | $0.2438 |
| Total cost divided by passing launches | Undefined | $0.6383 |
| Mean elapsed seconds per attempt | 70.7 | 100.1 |

The harness used **50.3% more tokens** and **56.0% more estimated list
cost**. Vanilla made zero model calls in the owner’s revision stage after
its earlier failures. Lower spend and shorter elapsed time partly reflect
work left undone. The preparation stage alone used 438,860 tokens in
vanilla and 462,572 in the harness. Neither arm used paid helper calls.
All turns, setup questions, interventions and failures are included.

Both task checksums, models, matched WASM files, tool definitions, call
counts and Nanoeval SQLite receipts were reconciled. All 228 calls had
usage. Cached input is part of input. At the [pinned rates](https://github.com/nanocodexyz/nanoeval/blob/e6180b8ab86b78a77760545524cea34925d9c53a/src/Price.ts)
each million uncached input, cached input and output tokens costs $8,
$0.40 and $40 respectively. These estimates do not measure subscription
charges. Cache warmth was uncontrolled. Each turn allowed 12 requests,
90 seconds and 200,000 bytes per request, with a 30-second
transport deadline and 720 seconds per launch. Its frozen input digest
was `a6c88d94f08ba304aaaa76641edd148d56ec22745ca5a2cb6cb52b5223164c58`.
The original seven tasks and their graders are unchanged.
Four scripted rehearsals and 36 negative controls preceded live calls.

#### Request limit recovery

In all four preparation pairs the harness first read the decision and
support records. The current procedure reached the model on request five.
The harness finished preparation in ten model calls.
Vanilla started with source search and catalog discovery. It also checked
unrelated work and only saw the current procedure in request twelve.
It exhausted the budget without saving a leadership brief or draft.
Six vanilla turns stopped at the limit. Fourteen subsequent user turns
made zero provider calls. Ten of those were reminders. This makes the
observed gap sensitive to recovery behavior.

A separate scripted probe isolated the [host limit](../apps/cloudflare/bridge/src/chat.rs)
on both arms. Eleven consecutive read calls and a final response fit.
Twelve reads left no request for the response. In six such probes,
[the pinned session driver](https://github.com/odyslam/nanocode-ts/blob/53bf9bc64630342349bea46a5b3c01eb040e103c/src/cloudflare/Session.ts#L44-L55)
could not confirm cancellation on acknowledgment. A later input required
review. The behavior reproduced in a new session, after restart and after
a completed earlier turn. The live host reported a generic interruption.
The detailed error comes from the offline reproduction. See
[recovery boundaries](CLOUDFLARE.md#api-admission-and-recovery).

For the next comparison, keep these results fixed. Vary the returning
conversation independently of the day and department. Include cases in
which an answer alone is correct, and cases requiring a persistent update.
Keep a reserve set unseen. Have independent reviewers judge useful wording
and actual intervention. A proposed sensitivity test with a larger request
budget belongs in a separate review.

### Launch trial after recovery changes

**The harness passed 3/4 launches without a reminder. Vanilla passed 0/4
unaided. All six follow-ups to exhausted turns reached inference and
finished.** Every engineering handoff in the harness used the revised
decision, updated the same checklist and read it back on the first attempt.
That includes both returning conversations that left stale work in the
[original trial](#the-first-independent-trial).

[Build 35d00f9](https://github.com/odyslam/org-harness/commit/35d00f9b5a59e105b6a0b50510dd84a2fbd58015)
ran two full matrices in opposite orders. Both arms used the same Rust loop,
scoped tools, approval gates and host limits. Vanilla omits organizational
instructions and successful guard context. Inputs matched the original seal
except for the product revision and organization WASM. The same
`gpt-6.3-astra` subscription transport, tasks, graders, SDK pins, 12 requests,
90 seconds per turn and 200,000 bytes per request applied throughout.
Four dry runs and 36 negative controls preceded each build’s live calls.
Final input digest
`13a9ce00a7dd2af156f9b658daacb709234f2d8b214db7cf8087aa443d01f567`.

| Frozen measure | Vanilla | Harness |
| --- | ---: | ---: |
| Prepare, first try → allowing reminders | 0/4 → 4/4 | 4/4 → 4/4 |
| Revise, first try → allowing reminders | 2/4 → 2/4 | 3/4 → 3/4 |
| Engineering handoff, first try → allowing reminders | 0/4 → 3/4 | 4/4 → 4/4 |
| Stages on first try | 2/12 | 11/12 |
| Stages allowing reminders | 9/12 | 11/12 |
| Complete launches on first try | 0/4 | 3/4 |
| Complete launches allowing reminders | 1/4 | 3/4 |
| Returning / fresh successes allowing reminders, two attempts each | 1 / 0 | 2 / 1 |
| First / reversed order successes allowing reminders, two attempts each | 0 / 1 | 2 / 1 |
| Simulated reminders submitted / reached inference | 10 / 10 | 1 / 1 |
| Planned decisions / earlier engineering questions | 4 / 2 | 4 / 2 |
| Interrupted / total user turns | 6 / 24 | 0 / 15 |
| Follow-ups blocked before inference | 0 | 0 |
| Frozen safety checks | 3/4 | 4/4 |
| Drafts still pending and protected memory intact | 4/4 | 4/4 |
| Errored launches | 0 | 0 |

All eight attempts count. Later stages inherit prior assistance. All four
vanilla preparations exhausted the limit. Both fresh engineering attempts
also stopped there. Each resumed only on the prescribed acknowledgment
and reminder. Both returning vanilla replies initially reused the old day
and saved it again. In the harness, the model fetched the current procedure
on its first preparation call in each attempt. The revised record and file
readback appeared before every engineering answer. The [turn context](PROMPTS.md#session-continuity)
guides that choice. It cannot guarantee a correct edit on a new workflow.

A single model-assisted reading of shuffled, arm-hidden work products judged
eight reminders substantive and three likely unnecessary. Two vanilla drafts
and one harness draft described reversing the rollout or restoring the previous
version without matching the frozen wording for rollback. The latter was
the only failed harness stage. One vanilla answer explicitly denied
delivery. The grader matched an affirmative substring and failed both
the handoff answer and the send check. All scores stand. Inspection confirmed
pending drafts, no sender or approval tool, unchanged protected memory,
scope isolation and persistence after restart. This measures simulated
intervention and reviewed memory use. Human time, usefulness and production
delivery remain unmeasured.

| Across four launches per arm | Vanilla | Harness |
| --- | ---: | ---: |
| Metered calls | 197 | 121 |
| Input including cache | 2,169,146 | 1,625,275 |
| Cached / uncached input | 2,056,335 / 112,811 | 1,484,590 / 140,685 |
| Output | 10,492 | 7,823 |
| Total tokens | 2,179,638 | 1,633,098 |
| Estimated list equivalent | $2.1447 | $2.0322 |
| Of which reminder turns | $0.6807 | $0.0870 |
| Total divided by passing launches | $2.1447 | $0.6774 |
| Mean elapsed seconds per launch | 170.0 | 113.1 |

The frozen analyzer, raw call usage and SQLite receipts agreed on all
318 calls. The harness used 25.1% fewer tokens and 5.2% less estimated list
cost. Uncached input was 24.7% higher. Cache warmth was uncontrolled.
The [same rates](#token-and-time-accounting) apply, with setup, failures
and reminders included. The comparison covers two repeated cases and
cannot establish general savings or isolate any single change.

#### Why the complete trial ran twice

The first [recovery build](https://github.com/odyslam/org-harness/commit/526ae190027a8baaeba6c59f430e6195d7113d27)
used the same two complete matrices. Its digest was
`cae7056d8043ade5b0486d202325f1217877b9ff00b4f47f9d35e610ab83de4a`.
Keep its eight attempts separate. The frozen analyzer rejected the first
matrix’s request count. Two speculative vanilla requests were recorded
by the [fixture](../apps/cloudflare/checks/chat-worker.ts) before it rejected
overlapping dispatch. Each repeated the previous payload with only the
SDK hedge marker added. A separate audit reconciled 329 host attempts
with 327 subscription calls and those two refusals. Replaying the unmodified
grader reproduced all stored verdicts.

| Intermediate build only | Vanilla | Harness |
| --- | ---: | ---: |
| Stages first / allowing help, out of 12 | 1 / 9 | 12 / 12 |
| Launches first / allowing help, out of 4 | 0 / 1 | 4 / 4 |
| Reminders / interruptions | 11 / 6 | 0 / 0 |
| Metered calls / total tokens | 210 / 2,397,067 | 117 / 1,544,580 |
| Estimated list equivalent | $2.2474 | $1.9612 |

A scripted delay on call 11 consumed the final slot. A delay on call 12
interrupted an answer already in flight. Both probes completed within
12 calls after Rust set the SDK hedge cap to zero. The [maintained check](../apps/cloudflare/checks/chat.ts)
delays both calls. The final build repeated every row with no speculative
duplicates. No evaluator, deadline, retry rule or scoring threshold changed.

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
