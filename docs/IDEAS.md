# Capability ledger

**Next, coordinate per-session history checkpoints across restarts (H07).**
Private foreground chat can [recover an earlier decision](#first-delivery)
and [check a current issue](#current-evidence). [Memory review](#human-evidence)
now checks who supplied the text before using it. Overlapping review windows
still need a shared progress policy.

Use the [implementation order](#implementation-order) for sequencing, the
[verification map](#verification-map) for coverage and the
[research mapping](#research-to-implementation-reconciliation) for the rationale.

| What works today | Where the evidence stops |
| --- | --- |
| Native guards inject current memory and task state. Reviewed procedures, account identity, server guidance and selected import references survive scripted compaction. | Four native backends and local workerd fixtures. The example Worker serves Claude and Codex. One-time binary inputs and recovery during compaction remain open. |
| The example Worker supports paged private recall in foreground chat. Local history stays separate. | Scripted Codex recovered an earlier turn after a Worker restart. Recall quality on conflicting evidence and production routing remain unverified. |
| Shared notes have explicit audiences, revision checks and publication receipts. Hosted private review starts paused and can run on a schedule. | One eligible session per hosted review schedule. No automatic consolidation across sessions. A human still selects the target of a hosted correction. |
| The example Worker routes owner task delegation, answers, timed follow-ups and acceptance. Team commands also expose draft editing and copy endorsement. | Owner task flow checked with scripted Codex. Endorsing copy cannot send it. External intake, aggregate quotas and production recovery remain open. |
| Members can post attributed space messages. The local desk can answer an explicit mention. | Hosted space agents, space account grants, shared review and deletion of native transcripts remain gated. |
| The example Worker can check a GitHub issue, refresh changed evidence and revise a private artifact by ID. | Scripted Codex and synthetic GitHub responses. Live account access, autonomous source choice and human assessment remain open. |

**How much is left?** Of 103 foundation rows, 49 are Checked, 36 Partial,
11 Open, 3 SDK and 4 Intentional. The [build queue](#current-open-foundation-gates)
contains 21 partial rows to finish and three selected open capabilities.
These counts describe contracts of unequal size. They do not measure product
readiness. Space, SDK integration, optional workflow and research rows are separate.

**What do the models tell us?** The latest [paired live runs](#live-codex-comparison)
predate the file and task reminders and selected imports. On the frozen suite
the harness passed 6/14 versus 0/14 for vanilla, with three vanilla verifier
errors counted as failures. On the separate proposed workflows it passed
8/8 versus 7/8. Estimated list cost rose 42.5% and 51.3% respectively.
The comparison isolates added policy and context on the same pinned runtime.
It does not establish cache savings, subscription charges or general superiority.

## Status meanings

- **Checked:** the named mechanical contract has credential-free automated checks. This does not establish model effectiveness or production readiness.
- **Partial:** working pieces exist, but the row's full behavior or integration remains incomplete.
- **Open:** no working application implementation of the described behavior.
- **SDK:** reuse nanocode's existing primitive. Its availability alone does not prove application integration.
- **Intentional:** retain the useful lesson without copying unsafe, dormant, incompatible or unproven mechanisms, or defer presentation explicitly outside this backend scope.

Default native and Cloudflare suites use scripted models. The [live comparison](#live-codex-comparison) has a separate authorization and evidence boundary. A bounded live Codex check also covers draft persistence, restart and corrected-memory retrieval. No row claims identical model effectiveness, cloud deployment or business success.
An item is not closed merely because its schema, prompt or underlying SDK capability exists.

## Decisions for partial items

The 36 partial foundation rows split into 21 to finish, 10 to validate and
5 for adapters only. Two partial optional workflow rows also belong to
adapters. The table includes both groups. Shared spaces are counted separately.

| Decision | Rows | Meaning |
| --- | --- | --- |
| **Finish** | 21 | Required foundation or host-composition work, bounded by the named exit gate and S1–S5 workstream below. Reuse existing SDK primitives first. |
| **Validate** | 10 | No additional generic mechanism is justified yet. Keep the existing behavior and run the named acceptance check; implement only a demonstrated gap. This is not a passed acceptance result. |
| **Adapter-only** | 7 | Excluded from the foundation build queue. Retain existing optional code and regression coverage; an enabled adapter must satisfy its own gate before use. This is not a claim of parity for that adapter. |

These decisions do not turn Partial into Checked. A mechanical test, a real-model
behavioral check and production acceptance are different gates. The excluded
expansions in each row are not a deferred promise to rebuild the whole desktop
product. Reopen one only for a concrete required workflow or host capability.
The implementation order groups overlapping rows into five named workstreams.
Shared-space host composition depends on private review and account isolation.
Each delivery includes its relevant validation rows. The committed foundation queue
also includes the selected Open items M09, M18 and the portable part of A09;
the other Open rows are not implicit build commitments.

## Architecture rule

The [SDK reuse map](SDK.md#reuse-boundary-across-the-upstream-organization) covers
the 18 active public repositories inspected in that snapshot. Reuse existing
primitives before adding code here. Follow the destination repository’s conventions.
Source availability does not establish licensing, installed compatibility or a
passed acceptance gate. The [matched fork pins](SDK.md#pinned-build-inputs) include the native hooks,
Cloudflare sessions and per-attempt plan checks directly. Native and WASM
consume Rust `6df98b6f9` with wrapper `53bf9bc64`.


| Layer | Existing primitives | Application responsibility |
| --- | --- | --- |
| Nanocode Rust core/runtime | SQL, gate log, query projection, lifecycle hooks, inbox, subagents, Code Mode, hands | Add a generic primitive only when these cannot express the contract. No application-specific policy in the SDK. |
| Rust organizational harness | `Brain`, scoped stores, `HarnessPolicy`, portable `org-harness-desk` controls, backend adapters, task permits, history policy | Memory, source authority, executive guidance, review, task and attention semantics |
| Cloudflare host | SDK Cloudflare `Session.run`, SQL, Plans and Durable Object storage/RPC | Authenticated admission, object routing, secrets, deadlines, scheduling and transport. Decisions remain in Rust. |
| Presentation (separate project) | Optional local preview in `apps/ui` | Both backend hosts serve JSON. Clients consume canonical commands and receipts. Human approval cannot be inferred from client text or model output. |

Cross-session history composes existing `SqlGates`, `GateLogIndex` and `LogQueryTools`.
It needs no new SDK inference loop, transcript format or TypeScript memory implementation.
The organization object stores bindings and shared knowledge; private session objects own native transcripts.

The foundation and optional workflow dependency boundaries are described in
`docs/FOUNDATION.md`. CRM is an example adapter, not the acceptance target for
organizational behavior. Generic evidence extraction has no connector, local
account, source-day or business-destination requirement.

## Foreground operation

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| F01 | Own the useful business result, not merely explain it. | `packs/executive`, `packs/business_development`; native operator | Partial | **Validate.** Run a bounded organizational goal through the existing native operator and inspect its useful artifact/effect and precise blockers. Keep the role policy; do not build a second goal controller or score confident prose as success. |
| F02 | Read the user's actual procedures rather than invent a new workflow. | Rust versioned `catalog`, `ProcedureRegistry`, `ContextSnapshot`; metadata discovery and exact-revision reads in native loops | Checked | Host admission must supply the actual approved project/runbook content; no filesystem crawler or automatic execution of procedure-like memory. The [matched case](#live-codex-comparison) checks selected account and procedure delivery. Real connector coverage and compliance remain separate. |
| F03 | Structured sources first; browser fallback for missing capability. | Host-reviewed account/capability catalog, exact installed tool contract validation and explicit health | Partial | **Adapter-only.** S1 admission is implemented; each installed source/browser adapter must bind the actual account, health, schema, coverage and host grant. Browser fallback and every connector are not foundation deliveries. Catalog metadata cannot authenticate an account or install a tool. |
| F04 | General computation, file joins and scripts complement business tools. | Rust `integrations/workbench`, nanocode virtual filesystem/shell, explicit durable hand-tool registration | Partial | **Finish S2.** Connect bounded private artifact revisions to hand inputs/outputs so multi-step computation can resume without copying datasets through chat. Retain explicit readback and fresh sandbox calls. Persistent host terminals, Python runtimes and package installation are optional hand capabilities, not a second execution engine in the harness or Durable Object. |
| F05 | Inspect failures, repair arguments and continue useful work. | Native loop, typed errors, tool-aware guidance | Partial | **Validate.** Exercise malformed arguments, stale IDs, unavailable tools and denied access through a representative installed adapter. The native loop and typed repair guidance already exist; add only repairs demonstrated by a failing case. Never use credential or permission escalation as recovery; adapter-specific work is P15. |
| F06 | Return useful files/URLs through a deliverable interface. | Rust versioned artifact store, native model tools and desk preview/edit/download | Partial | **Finish S2.** Add bounded private binary artifact/attachment transport, exact-version download and non-executing previews alongside UTF-8 deliverables. Host-returned HTTPS references must disclose whether content was fetched and verified. No arbitrary URL fetch/proxy or automatic public hosting. |
| F07 | Progress by meaningful phases; self-contained evidence-backed handoff. | Role packs and task outcome tools | Partial | **Validate.** Have a human assess a long workflow for meaningful progress, usable handoff, evidence and unresolved work. Role packs and task outcomes exist. No extra progress agent or mandatory phase machine without an observed failure. |
| F08 | Completion is proportional readback, not exit status or enqueue acknowledgment. | Action receipts and task states | Partial | **Validate.** Run a permitted effect through its adapter and compare the intended fields and requested source coverage. Generic receipts and task states exist; mocks are not live acceptance. Do not turn this into a universal business-success verifier; adapter receipts remain A08. |
| F09 | Concrete follow-up proposals instead of vague offers. | Task catalog, source-grounded learning proposals | Partial | **Finish S5.** Use the canonical task catalog for source-backed follow-up proposals, then separately review recurrence, scope and budgets before activation. Reuse the S4 scheduler; do not create a second workflow-card database or infer recurring authority from a suggestion. |

## Prompt and loop

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| P01 | Preserve native model/tool loop and authentic upstream prompts. | Nanocode Rust backends; `integrations/nanocode` and compatible Claude adapter | Checked | Broader live model compatibility and matched work quality |
| P02 | Layer operating policy separately from native prompts. | [Stable workflow first](PROMPTS.md#prompt-reuse), session-scoped SDK key, native and hosted Codex wire checks | Checked | Provider cache hit rates under diverse sessions and live department packs |
| P03 | Inject current scope/account/date and relevant indices on admitted input. | `UserPromptSubmit`, `TurnContextSource`, `Brain`, fresh observation time last | Checked | Real connector metadata; hosted foreground has bounded current-authority provider egress, while hosted task hooks/egress check admitted events; aggregate budgets and crash-boundary qualification remain open |
| P04 | Preferences are pinned; live memory is separately refreshed. | Rust complete personal preference snapshot and fingerprint; per-turn additions/changes/removals check plus every selected memory revision, independent of index pagination | Checked | Legacy string preferences are explicitly unreviewed; catalog-backed platform voice/procedure refresh is checked in P05/F02/P10. No erasure of retained prompt/history text |
| P05 | Writing voice belongs to the right user/platform. | Rust catalog platform selection references pinned personal preference revisions; drift and reviewed replacement use existing memory | Checked | Real writing quality remains unverified. No voice database, automatic style learning, shared personal voice or silent preference refresh. |
| P06 | Instructions must match the installed tool mode and schemas. | `ContextSnapshot::tool_guidance`, installed names and catalog pin, conditional turn guidance and direct indexed reads ([paired evidence](#live-codex-comparison)) | Checked | New connector direct/Code Mode contracts must receive boundary checks |
| P07 | Pre-tool hooks enforce identity and current authorization. | `HarnessPolicy`, native Rust loop guards and compatible Claude hook bridge | Checked | Portable reviewer now checks source/attempt/membership at tools and every provider request; future host capabilities and recovery paths must participate |
| P08 | Conditional Stop policy enforces durable task handoff, not universal criticism. | `HarnessPolicy::task`, native blocking stop guard | Checked | Hosted task permits are connected; broader crash-boundary and real host/provider acceptance remain |
| P09 | Hook failures fail closed; interrupted hooks are not silently repeated. | Nanocode native lifecycle receipts and simulator invariants | Checked | Production recovery of every interrupted hook phase |
| P10 | Configuration changes need effective refresh, not new wrapper objects. | Rust catalog pins account/configuration, procedure bodies, capability descriptions/schemas and exact backend/model; installed-contract check and current-authority hooks/egress | Checked | Actual native next-call/restart checks cover reviewed replacement, not hot swap. Hosts still own tool-mode/effort, secrets, routing and transports; a newly exposed setting must receive its own effective-change check. Old sessions/tasks fail closed after catalog drift, never rewrite history. |
| P11 | Compaction restores selected procedure, identities and unresolved work. | [Bound identities and fresh session references](PROMPTS.md#session-continuity), local manual compaction and hosted automatic compaction across all four backends | Checked | Synthetic transport. Next-turn references do not establish immediate mid-turn restoration of dynamic state, real summary quality or crash recovery during compaction. |
| P12 | Attachments, server instructions and task reminders are effective context. | [Selected imports](PROMPTS.md#selected-documents), [reviewed account guidance](CATALOG.md#server-guidance) and task references survive compaction. Exact reads check identity, scope and revision. | Partial | **Finish S3.** Reuse S2/F06 admission and native input types for non-imported external files. Imported text is retained and must not stand in for transient attachments. |
| P13 | Optional advisor calls are explicit, not a mandatory critic. | Native model/tools can compose bounded helpers | Intentional | No hidden universal critic; the application helper interface is tracked separately in B18 |
| P14 | A reviewed replacement creates a new immutable session, not a rewritten conversation. | Local and hosted Rust session APIs; `SessionRegistry::prepare/claim_start`, stale review rejection and same-ID receipt recovery | Checked | Local/hosted foreground uses the existing Rust loop. H06 covers bounded discovery and history scans. S2 still needs conversation receipt paging. A startup claim does not prove model completion. |
| P15 | Small pre-tool repairs reduce friction without inventing authority. | Installed-tool guidance and typed repair errors | Partial | **Adapter-only.** Keep generic typed errors and installed-tool guidance. Implement path/schema/skill argument repairs only inside an enabled adapter after a demonstrated failure, with observable repaired arguments. Exclude a central permissive rewrite layer or account/permission guessing. |

## Memory and learning

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| M01 | Keep transcripts, sources, semantic memory, preferences, actions and attention distinct. | Separate Rust stores and private session gate logs | Checked | Retention/deletion across backups and future connectors |
| M02 | Shared organizational knowledge with narrower project/personal boundaries. | `core/harness/src/organization`, scoped memory access | Checked | Production identity; multiple project memberships per principal |
| M03 | Default reusable knowledge to organization scope only with publication authority. | Local and authenticated hosted review APIs; explicit audience, separately saved copy and Rust approval | Checked | Human sanitization and live deployment remain unverified; no automatic raw transcript publication |
| M04 | Index first, retrieve relevant bodies, avoid universal note injection. | Memory index pages, `memory_search`, `memory_read` | Checked | Retrieval relevance and semantic recall on real tasks |
| M05 | Mutable facts require fresh source verification. | Observation/save age, source tools, workflow guidance | Partial | **Validate.** Check that an agent encountering stale memory consults a current authorized source and reports unavailable evidence honestly. Age/provenance guidance already exists. Live reads belong to source adapters, not a new universal freshness oracle. |
| M06 | Preserve provenance and distinguish inference from observation. | Note provenance, exact source revisions, uncertainty | Checked | Retained provenance is metadata, not authentication of an external source or proof that an interpretation is true. Semantic extraction quality and external source identity remain unverified. |
| M07 | Correct existing concepts, keep index consistent, verify persisted result. | Local typed revision-targeted proposals; hosted human-selected target inspection, saved edits, CAS correction, index/readback and receipt reconciliation | Checked | Hosted model proposals do not yet carry typed correction targets (M13). Real consolidation, automatic target selection and contradictory evidence handling remain unverified. |
| M08 | Prefer no learning over weak guesses; review before publication. | Bounded reviewer, `org_learning_propose`, candidate review | Partial | **Validate.** Assess grounded learning, missed corrections, weak-signal abstention and contradiction handling with human-labeled examples and later authorized real-model runs. Publication controls are implemented; no amount of fixture coverage proves semantic precision/recall. |
| M09 | Learn narrowly on connection from the exact account. | Imported-source review foundation | Open | Real connection trigger, source capability cut and account-qualified sampling |
| M10 | Learning and heartbeat activation are independent; opt-out stays disabled. | Independent local toggles; authenticated `memory_review` starts paused per private foreground session and checks revisions on enable and pause | Partial | **Finish S5.** Carry the existing independent learning/attention controls through connection events and hosted schedulers. Explicit disablement must survive reconnect, restart and changed accounts. Reuse controls, not another settings service; enabling one cannot enable the other. |
| M11 | Periodic review consolidates corrections with a lock and incremental cursor. | Portable review controls; Rust `memory::hosted` durable admission, request/attempt budgets and committed-gate cursor; shared private alarm drives native inference and commits review state and scheduling together | Partial | **Finish S3.** Coordinate bounded reviews over the same authorized member/project/account session catalog with per-session cursors and a consolidated private review queue. Keep private evidence at its authorized owner; only reviewed copies enter shared memory. Resolve overlapping windows, conflicts and interrupted runs; no organization-wide transcript crawler. |
| M12 | Interrupted review is incomplete, not successfully empty. | Portable and hosted attempt states; explicit acknowledged retry; cursor advances only after successful native receipt and source/memory/finish discipline | Checked | Four-provider offline alarm, budget, pause, timeout/restart and revocation checks; production faults and monetary billing reconciliation remain unverified |
| M13 | Semantic memory types describe concepts, not the connected app. | Typed preferences/procedures/reference notes; local reviewer can target an exact existing revision, hosted human editor selects kind/target | Partial | **Finish S3.** Let the hosted reviewer propose a typed existing concept ID/revision plus evidence and conflict rationale after reading it. Its current draft schema has no typed kind/target; a textual conflict in uncertainty is not that contract. The member still inspects/approves the replacement. Avoid automatic merges, preference overwrites or a new vector/knowledge-graph store. |
| M14 | Learn from genuine human input. Historical instructions grant no current authority. | [Human evidence](#human-evidence) uses nanocode input classes, typed events, private receipts and exact excerpt checks. | Checked | Native/WASM checks cover private prompts, keyed corrections, final edits, generated events and unverifiable input. No automatic publication, shared-space review, new input endpoints or recovery of unverified legacy messages. |
| M15 | Sources may be incomplete, unavailable or checked-empty. | `evidence.rs`, source coverage and pagination checks | Checked | Apply same contract to every live adapter and sweep |
| M16 | Team references are relevance-scoped and refreshed on use. | Live authorized memory tools instead of reference cache polling | Checked | Hosted read scaling, recovery and relevance selection |
| M17 | Contact lookup is separate from relationship/context learning. | No contact store | Open | Stable account-qualified identities, ambiguity and safe deduplication |
| M18 | Connector-specific learning can improve a reusable guide. | Procedure notes, no connector-guide writer | Open | Reviewed versioned guide changes, source authority and runtime refresh |

## Backend portability

The target is every backend enabled in the host's nanocode instance, not every model routed through the Claude harness.
Provider-native prompts, tool shapes and execution loops stay with their selected backend.
Shared organizational policy must not silently disappear when the backend changes.

| ID | Requirement | Implementation / status | Remaining gate |
| --- | --- | --- | --- |
| G01 | One Rust organizational policy for every backend | Checked: `HarnessPolicy` implements nanocode `LoopGuard`; Claude compatibility API remains | Live business acceptance |
| G02 | Reuse the instance's enabled backend rather than forcing Claude | Checked for `Session.connect`, local operator, task worker and reviewer across four backends. The example Cloudflare host enables Claude and Codex. Its Codex fixture exercises device sign-in, sealed vault, native tool use, reviewed organization memory and session isolation through the SDK relay client. | Synthetic owner task turns run in workerd. Verify deployed relay, subscription limits and live task behavior separately. Other host transports need separate qualification. |
| G03 | Required hooks cannot silently downgrade | Checked: required manifest hooks, SDK unsupported-backend rejection and WASM capability negotiation | Identical Rust commits and tree-bound WASM receipts required; stale artifact rejected. Native Codex/Pi guard request IDs and all four WASM backends checked, with unpatched native/WASM negative controls; exhaustive compatibility remains |
| G04 | Generic lifecycle primitives belong in nanocode Rust | [Rust proposal #1635](https://github.com/nanocodexyz/nanocode/pull/1635) covers turn start, resume, pre-tool, stop and interrupted hook failures. Native/WASM results match on seeds 1, 17 and 101. Five mutations detected. | Draft. On fork 6df98b6f9, 35 simulator jobs failed and nine canaries were missed. All 44 exited with the same codes in the upstream 4492fcd4a diagnostics. Claude memo peak measured 3,527,672 bytes against 3,526,518 allowed. Upstream also exceeded that limit at 3,527,632. SDK release qualification stays open. |
| G05 | TS transports data, never copies memory/approval policy | [Wrapper proposal #347](https://github.com/nanocodexyz/nanocode-ts/pull/347) carries the Rust callback through Cloudflare. Chat, tasks and review use SDK exact-request execution. Package boundary and four-provider workerd checks pass. | Draft. Resolve the upstream patch fixture build and qualify a released pair. Keep private settlement and alarm updates atomic. |
| G06 | History, memory and tools retain the same scope across backends | Checked: all four local workerd native-loop fixtures, mixed-backend private recall, restarts, task input/follow-up, denied acceptance and mid-turn revocation; native/WASM guard results match | Live providers, the full mixed-backend matrix and exhaustive crash/compaction acceptance |
| G07 | No fallback to a different backend or missing guards | Checked: unavailable policy fails closed, rejected work stops, tool-boundary revocation prevents next model egress | Full recovery fault-injection sweep and deployment |
| G08 | Authenticated hand attachment is a resource grant, not RBAC | Rust one-use lease and canonical tools-only catalog; authenticated desk issue/inspect/revoke through host-selected scope and policy, review CAS and explicit uncertainty; nanocode Remote/HandCore and dispatch/result authority rechecks | Production authentication integration and cloud deployment; hosted Pi attachment fails setup until its embedded execution path supports this contract |

## Private history

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| H01 | Native resume is not a fabricated transcript in a new user message. | Nanocode session runtime and gate store | Checked | Long-running and automatic-compaction acceptance |
| H02 | Retrieve prior human/assistant context before asking for repetition. | Local `Brain::history_tool` and optional Cloudflare `history_sessions` / `history_query` transport | Checked | Worker foreground chat uses both tools after restart. Evaluate recall on incomplete and contradictory evidence separately. |
| H03 | History visibility is exact member/project/account, not shared-memory access. | `history/remote.rs`, scoped registry, reader binding | Checked | Authenticated production gateway; explicit separate sharing policy if later requested |
| H04 | Keep transcripts in private session objects, not organization memory. | Cloud `History.ts`, Rust reader over native `SqlGates` | Checked | Production retention, deletion and encrypted storage operations |
| H05 | Revalidate before read and release; stale membership cannot release new text. | Rust `RemoteHistory::validate`, private RPC transport | Checked | Instant cancellation of already-dispatched model requests is not guaranteed |
| H06 | Bounded results identify truncation. Empty results do not establish complete historical coverage. | [Worker recall](CLOUDFLARE.md#private-history) pages authorized session IDs, limits SDK SQL by retained gates and bytes and offers role-aware gate pages. | Checked | [First delivery](#first-delivery) covers private foreground recall. It excludes unpaged management lists, hard CPU deadlines and automatic cross-session review. |
| H07 | Periodic history import uses committed event cursors. | Local import checkpoints and hosted per-session export support request IDs, timestamps and plain inline or uncompressed chunked prompts. | Partial | **Finish S3.** Coordinate per-session cursors across eligible review windows. Test overlap and restart. Compressed or external references and lost ranges must remain explicit gaps until supported. |
| H08 | Compaction loss and projection omissions remain visible. | Export reports compacted range and omitted reasoning/tools/provider blocks; no automatic review across missing human context; unfinished live conversations defer without charging a model request | Partial | **Validate.** Keep the implemented compaction/omission reporting and refusal to review missing human context. Verify it against the current retained-history formats and supported projections. Deliberately omit reconstruction of deleted/compacted archives; H07 covers any newly supported reads without claiming archival completeness. |

## Shared spaces

This extension is separate from the original-research partial-item totals above. A space is shared research ground, like a chat channel: its own name, goal, members and notes, owned by the organization instead of one member or project.
The generic SDK guard request-identity fix is shared across native and WASM. The harness owns membership, memory scope, review queues and recorded approvers; the host proves who sent each turn and owns connected-account grants.
Private owner tasks can already run on the Worker. Hosted space execution
requires additional sender, grant and history checks. The Team API handles
people-only messages while the private inference service refuses space scopes.

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| S01 | Any member creates a space with a goal, contributors and viewers; private sessions keep working alongside. | `organization::Space`, `Scope::space`, scope-keyed stores; authenticated hosted workspace create/member/archive controls through Rust `desk::hosted` | Checked | Renaming, shared conversation/review transport and execution admission; management alone grants no account or transcript access. |
| S02 | Each turn and each steered message records its sender; the guard rechecks all of them. | `spaces::SpaceTurns`, `Brain::authorize`, `HarnessPolicy` | Checked | Exact-request `Brain::for_space_turn`, composed catalog checks and pre-dispatch authorization tested natively/WASM, including a revoked queued sender and no-tool request. The local desk admits `@agent` mentions from authenticated contributors; Cloudflare space admission remains disabled. |
| S03 | Space proposals wait in a shared queue any contributor can accept, recording the reviewer. | `runtime::spaces::SpaceMember`, `DeskState::apply_as` | Checked | Authenticated shared-queue host routing and current-contributor admission; no bundled UI. |
| S04 | Space-owned drafts, tasks and documents record the contributor who approved, answered or accepted. | `ScopedActions::approve_as`, `ScopedTasks::change_by` | Partial | Task-worker execution and authenticated host control of space-owned tasks. |
| S05 | Space sessions see organization memory and the space's notes only; members find space sessions in history. | `MemoryAccess::shared`, `member_history_tool` | Partial | Hosted history catalog and Cloudflare session admission |
| S06 | A space never uses a member's private connected account. | Space account binding, space-scoped `AccountAuthority` | Partial | Host-side connected-account grants for spaces |
| S07 | Archive keeps history readable; delete removes the space's stored work. | `archive_space`, `delete_space`, `spaces::purge`; hosted archive/reopen controls | Partial | Hosts must delete native transcripts of returned sessions before exposing deletion. The workspace API deliberately exposes no deletion until cleanup is composed. |
| S08 | Members chat in a space with attributed, shared history; ordinary posts run no model, `@agent` mentions ask the space's agent. | `spaces::SpaceMessages`; desk `space_create`/`space_member`/`space_messages`/`space_send`/`space_stop` in the shared `Team` handler; local desk runs mentions through `SpaceTurns` and `Brain::for_space_turn` in the space's own session | Checked | Push delivery instead of polling, edits/deletes, steering mentions into a running reply, and agent turns on the Cloudflare host (mentions there report unavailable). |

## Actions and review

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| A01 | Prepare a typed durable work product before human approval. | `actions.rs`, `ActionTools`, local desk | Checked | Real platform/account/destination adapters |
| A02 | Discover canonical actions across sessions before creating another. | Scoped action list/read and metadata index | Checked | Semantic intent deduplication and explicit team visibility policy |
| A03 | Revise the same ID at the exact revision. Edits invalidate review. | Action revision CAS and shared Team edit commands | Checked | Check account and attachment changes in each enabled destination adapter. |
| A04 | Reply requires structured conversation and parent-message identifiers. | Typed `Destination`; nonempty identifier validation | Checked | An adapter must ground those identifiers in an observed account-bound thread and preview, then verify actual provider threading semantics. Stored strings alone are not an observation receipt. |
| A05 | Human sees current copy and context. Copy approval cannot send. | Team `snapshot`, `draft`, `revise`, `endorse` and `dismiss_action`. Portable checks cover stale and foreign endorsements and `send_authorized: false`. | Partial | **Finish S2.** Verify the full edited-copy flow via authenticated Worker HTTP, including restart and stale rejection. Bind a grounded destination preview to the current copy and account before separate effect approval. |
| A06 | Model cannot approve, send or accept on the user's behalf. | Restricted manifest, separate host command path | Checked | Audit every new connector and host command against this boundary. |
| A07 | Dismiss only explicit abandonment; never unsend or hide uncertain execution. | `actions_dismiss`, lifecycle restrictions | Checked | Intent quality remains model policy; real provider cancellation is separate |
| A08 | Claimed, dispatched, unknown, accepted and readback-verified are different. | Action state machine and reconciliation demos | Partial | **Adapter-only.** The portable claimed/dispatched/unknown/accepted/verified lifecycle is implemented. Require each enabled writer to supply actual provider identity, intended-field readback and read-only uncertainty reconciliation. No foundation-wide promise of exactly-once delivery or new automatic sender. |
| A09 | External actions need account routing, previews and versioned schemas. | Typed generic action contracts only | Open | Platform adapters preserving kind-specific fields and source identities |
| A10 | Provider success does not prove the business goal succeeded. | Outcome language, reviewable task handoff | Partial | **Validate.** Evaluate goal-specific evidence and human acceptance separately from provider acknowledgment using existing task handoff. Do not build a generic success classifier or change Accepted into business success. |

## Attached tasks

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| T01 | Task attachment is conditional; bind current task in the host. | `TaskTools`, exact binding, `task_start` context | Checked | Hosted exact-event permit is connected; real provider intake remains unverified |
| T02 | Persist the underlying job, rationale, success criteria and constraints. | Task catalog and role guidance | Partial | **Validate.** Inspect real task records for the underlying job, rationale, constraints and measurable success criteria. Persistence and role guidance exist; add prompting changes only for observed formulation failures, not a second planning service. |
| T03 | Record, revise and dismiss canonical unstarted tasks across sessions. | `tasks/catalog.rs`, native CLI and local task API | Checked | Cross-department task visibility if explicitly authorized |
| T04 | Starting work requires explicit human intent. | `create` records only. `start` starts a recorded task. `delegate` records and starts atomically. | Intentional | Keep human start authority in both paths. The model cannot start its own recorded work. |
| T05 | Questions persist and answers resume the exact task. | Typed requests, exact answers and same-session hosted Codex continuation | Checked | Shared-space sender admission remains separate. |
| T06 | Update/delete a pending question without losing identity. | Exact question ID/revision and reassessment event | Checked | Multiple simultaneous requests are not implemented |
| T07 | One-shot external follow-up is distinct from recurring automation. | Due/update/cancel state and same-session continuation | Checked | Real awaited-reply watcher; multiple concurrent slots |
| T08 | Stop only after durable question, follow-up or reviewable handoff. | Native Rust Stop hook and task state | Checked | Stronger business completion is a separate acceptance gate |
| T09 | Reviewable is distinct from human acceptance. | Hosted owner acceptance after review and refusal for an unrelated member | Checked | Validate real workflow decisions. |
| T10 | Autonomous execution should not require stopping the desk. | Local worker, Rust owner pass, organization and private SDK wake indexes, SDK session driver and independent acknowledgment recovery | Partial | **Finish S4.** Add aggregate caller quotas, external event intake and deployed crash and cancellation checks. |
| T11 | Per-event permits survive state changes without renewing old authority. | Exact reserved revision, latest event, original admission time and stored deadline. Rust rejects late success. | Partial | **Finish S4.** Exercise revocation and cancellation between every hosted dispatch boundary, including cold starts. |

## Continuation and attention

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| C01 | Persist external events before wake; distinguish enqueue from consumption. | `continuation.rs`, task outbox/native inbox | Partial | **Finish S4.** Expose authenticated host event intake over the existing outbox/native inbox; persist before wake, deduplicate stable event IDs and record admission versus consumption. Host-supplied events are not human answers. Real webhook transports remain optional adapters. |
| C02 | One owner delivers native background-task notifications. | Nanocode native task/subagent runtime | SDK | App-level long background-work acceptance without duplicate reentry |
| C03 | Never replay dispatched or uncertain effects because a lease expired. | Action reconciliation, task worker attempt records | Checked | Production faults at every remote boundary |
| C04 | Reply waits match exact messages, can cancel, and distinguish timeout. | One-shot task timer only | Open | Provider-specific watch/match/cancel/expiry lifecycle |
| C05 | Human/browser waits are not inactivity failures. | Durable hosted task questions and authenticated same-session answers | Partial | **Finish S2.** Preserve foreground handoff, separate waiting from execution time and recheck the responding identity on continuation. |
| C06 | Fresh heartbeat uses stable handoff, recent activity and account map. | Local deterministic attention and source state | Partial | **Finish S5.** Run an opt-in, bounded native attention turn using stable scoped handoff, recent authorized activity and the S1 account catalog. Consult canonical tasks/actions and propose useful work. No mandatory foreground prepass, shared private transcripts or automatic sending. |
| C07 | Advance sweep anchors only with truthful coverage/effect receipts. | Explicit local source coverage | Partial | **Finish S5.** Persist per-source sweep checkpoints only from truthful coverage receipts; incomplete/unavailable sources retain their prior anchor. Separate successful inference from covered sources and verified effects. Do not advance every source because the model produced a final answer. |
| C08 | Suppress unchanged backlog; changes may resurface it. | Local attention snooze/dismiss/source-revision behavior | Partial | **Finish S5.** Reconcile stable source/task/action IDs and revisions with snooze/dismiss reasons before resurfacing work. Check unchanged versus materially changed backlog. Semantic similarity may assist review, but must not silently suppress unrelated obligations or require a model call for every notification. |
| C09 | Explicit pause survives restart; learning and attention remain independent. | Persistent local settings | Checked | Hosted scheduler obeys pauses and source/member revocation |
| C10 | Resume/coalesce missed schedules without duplicate execution. | One-shot wake, persisted reservation deadline and exact settlement after lost admission. The shared session alarm preserves coincident task and review deadlines through pause, drain and restart. | Partial | **Finish S4.** Qualify missed occurrences across deployment and cancellation. Recurrence requires its own approval. |
| C11 | Automation dispatched, terminal and effect-verified are distinct. | Native inbox and action/task states | Partial | **Finish S5.** Add explicitly approved recurrence around S4 task execution with visible occurrence, dispatch, terminal and effect states. Keep recurrence approval separate from external-action approval. Exclude a general workflow/DAG builder and do not treat enqueue as completed automation. |
| C12 | Mobile capture is an optional scoped input with idempotent sweep. | No mobile capture service | Open | Authorized intake, pending/read/swept state and selective review |

## Tools and product

| ID | Capability | Owner / existing implementation | State | Remaining gate |
| --- | --- | --- | --- | --- |
| B01 | Critical business verbs must be discoverable, not hidden behind generic names. | Always-installed Rust `org_catalog_list`, `org_procedure_read`, `org_capability_read`; native composition checks actual descriptors | Checked | Real connector installation and discovery relevance remain adapter acceptance. Unconfigured is unavailable, not checked-empty; no semantic search service or second MCP implementation. |
| B02 | Account/self identity is part of the effective tool contract. | Rust catalog exact account, self identity, health and configuration revision in turn context and capability reads | Checked | Host must supply truthful, redacted current metadata and route the actual tool to that account. Native/WASM isolation and stale rejection are checked, not live OAuth or connector health. No RBAC engine. |
| B03 | Translate business concepts into vendor arguments deterministically. | Rust Attio company/schema/list reader and relationship-notes PATCH/readback adapter | Partial | **Adapter-only.** Retain the bounded CRM example and regression checks; do not expand vendor field semantics or install a live writer as foundation work. New business adapters own deterministic translation, current schema and readback. There is no generic abstraction that makes all vendor operations correct. |
| B04 | Useful compact results retain IDs, provenance and a detail path. | [GitHub Issues](CLOUDFLARE.md#github-issues) in private Worker chat uses `CompactRecord`, `Detail`, `validate_compact_page` and `SourceReader`. | Checked | [Current evidence](#current-evidence) covers one host-bound account, pagination, explicit omissions, changed detail and reauthorization. Imported documents retain their original shape. Live access and usefulness remain separate. |
| B05 | Tool result advice can guide repair but cannot grant authority. | Rust scoped catalog tools, native guards, host-only mutation/approval commands; adversarial recalled advice in four hosted native loops | Checked | Checks establish the named deterministic boundaries: foreign-scope arguments rejected, no model catalog/grant/approval tools, no publication or action. They do not prove model immunity to arbitrary prompt injection or real repair quality. |
| B06 | Person, candidate contact, deliverability and ownership are different. | No enrichment provider | Open | Grounded identity/ambiguity and unknown/error/negative distinctions |
| B07 | Pagination must retain coverage and stable source identities. | `SourceReader` coverage contracts | Partial | **Adapter-only.** Keep generic incomplete/empty/available coverage contracts. Each enabled connector owns its paging, stable cursors and cross-run reconciliation because offset/message-ID semantics differ. Do not build a universal source synchronization engine or expand account-wide collection by default. |
| B08 | Artifact staging/download/office transforms require actual host capability. | Draft text export, SDK file primitives | Partial | **Finish S2.** Finish authorized file staging/upload/download and exact artifact inspection using existing hand/storage capabilities. Preserve originals and explicit conversion failures. Office/PDF transformations are optional host tools; no bespoke document-conversion stack in the foundation. |
| B09 | Local research CSV is not a CRM synchronization or identity graph. | No research CSV adapter | Intentional | Add only if needed; require explicit semantics and write receipts |
| B10 | Browser pages belong to sessions; stale handles fail. | Nanocode browser/computer primitives | SDK | Install authorized browser hand, page ownership and takeover integration |
| B11 | Shared browser cookies are not account isolation. | No browser host exposed | Open | Explicit account/profile isolation and disclosure policy before enabling |
| B12 | Shell startup, tool health and recovery make capabilities usable. | Local setup/preflight, owner-only subscription controls, host checks and pinned artifacts | Partial | **Finish S2.** Local settings distinguishes missing, invalid and unreadable ChatGPT credentials; the headless host distinguishes unavailable/uncertain vault state from signed-out, without leaking credentials. Make host capability/health diagnostics available before agent startup and on failed hand attachment, with bounded redacted errors and exact configuration identity. Reuse nanocode host execution/health primitives; no desktop login-shell bootstrap or automatic installation. |
| B13 | Credential refresh is account/version-scoped and coalesced. | Nanocode auth/transport and maintained nanocode-ts Plans/PlanVault/Egress | SDK | The host checks provider/model compatibility. SDK `beforeDispatch` rechecks authority after injection and refuses an unreserved 401 retry for Claude and Codex. Unavailable status stays unknown. Verify real refresh contention and relay failures. |
| B14 | Safe config changes compare reviewed versions and verify health. | No connector installer or autonomous configuration writer | Open | Versioned reviewable patches and bounded installation repair; not a general planner |
| B15 | Review UI displays canonical lifecycle and saves current edits. | Backend routes serve JSON only. The optional local preview is a separate client of canonical Rust controls | Intentional | Presentation is explicitly deferred to a separate project. Future clients must render canonical lifecycle, persist current edits and obtain distinct human approval. This row is not backend parity or a foundation build commitment. |
| B16 | Ambient suggestions are optional capture, not the foreground executor. | No ambient OS capture | Open | Explicit consent, bounded observation, grounded proposals and privacy controls |
| B17 | Migration must inventory assets and distinguish omitted state. | No full reference migration importer | Open | Memory/workflow/preference import with provenance, dry-run and retention policy |
| B18 | Explicit cheaper-model helpers can isolate bounded judgment or extraction. | Rust ephemeral source summarizer: exact model, one request, byte/token/time budgets, memory-only nanocode session, no tools, validated summary receipt | Partial | **Validate.** Measure existing explicit bounded helpers for task usefulness, confidentiality and cost versus the foreground path before expanding them. Reuse native model/subagent primitives if a concrete advisor case warrants it. Exclude a new advisor framework, automatic cheaper-model routing and a universal critic. |
| B20 | Keep optional workflows outside the foundation. | Separate `workflows/crm-core` and `workflows/crm` crates; generic `evidence::media` and `evidence::extract`; dependency gate and native/WASM extraction parity | Checked | Additional host adapters must enforce their own source coverage, exact-model capabilities and publication approvals |
| B19 | Recovery remains usable when agent startup or a connector fails. | Local validated setup, provider sign-in independent of inference and hand controls; no connector recovery session | Partial | **Finish S2.** Preserve credential-storage diagnostics (B12), then expose exact failing account/configuration identity and bounded host-directed recovery independently of inference; reread health after repair. Reuse upstream credential/egress primitives when available. No autonomous installer or grant expansion. |

## Optional workflow example: bounded CRM

| ID | Capability | Implementation / status | Remaining gate |
| --- | --- | --- | --- |
| W01 | Read the actual procedure and memory before preparing work | Checked: private file import, host-selected procedure, canonical memory revisions and context digest | General runbook discovery and real-model compliance |
| W02 | Ground a change in actual source evidence | Partial: imports, live metadata, observed-text and confirmed available-chat-day summary receipts; exact peer/company mapping, repeated raw-page traversal and context/age checks | **Adapter-only.** Retain this optional workflow and its honest available-history coverage. Live reader acceptance, hidden/deleted history and additional account/Calendar/member-DM collection are not foundation milestones. Never relabel unavailable source coverage as complete. |
| W03 | Resolve one existing company/list entry without guessed creation | Checked: Rust Attio company/schema parser, bounded full list paging, duplicate and incomplete-read rejection | Live route/permissions and concurrent pagination acceptance |
| W04 | Prepare an inspectable result, not a prose promise | Checked: private durable before/after proposal and CRM desk review | Broader fields and binary deliverables |
| W05 | Exact human approval through the designated writer | Checked: authenticated host command, pinned scope/connection, current context checks; no model execution tool | Deploy only through an explicitly approved writer route; no new writer activated |
| W06 | Read back the intended field and never replay uncertainty | Checked: persisted per-target claim before dispatch, readback-only recovery, restart and new-ID replay rejection | Real provider faults; remote UI edits are not atomic with this adapter |
| W07 | Reuse one Rust behavior natively and in WASM | Checked: portable state/request parity, native loopback HTTP and guarded scripted inference | Hosted CRM transport and all-provider live acceptance |
| W08 | Reuse the existing authorized source reader without widening authority | Checked: Rust host attachment for explicitly selected local-daemon and legacy MCP-child protocols, exact daemon generation, read-only command allowlist, expiry and admission rechecks; no autostart/fallback | Live reader acceptance and remote hand transport |
| W09 | Preserve source privacy and honest coverage | Partial: raw text isolated in a disposable nanocode MemoryStore run, validated paraphrases and IDs only in durable receipts; exact-summary CRM review; no short-page exhaustion assumption | **Adapter-only.** Retain ephemeral storage and summary-only receipts. Real confidentiality/accuracy, provider retention and end-to-end usefulness remain unpassed acceptance gates for this optional adapter. Do not expand CRM collection or claim provider non-retention to close the foundation ledger. |
| W10 | Separate ephemeral judgment from durable shared memory | Checked against mocks: four native backends, no tools/hand/history sink, redacted failures, bounded paraphrase/citation gates, no automatic learning import | Real provider acceptance, human confidentiality review, hosted semantic adapter and approved writer deployment |
| W11 | Require complete-day evidence before feeding the approved workflow | Checked against fixtures: Rust raw-page proof, repeated in-memory text/metadata comparison, no model call on gaps; native foreground tool invocation retains no raw body in provider requests or gate logs; local API summary-only version-one plan export with exact peer/day/company/count/cursor binding and stale-plan rejection | Reviewed reader installation, live acceptance, person-linked interactions, opaque media/content-bearing service days and whole-plan writer/readback acceptance; no automatic apply |
| W12 | Interpret real chat-day content without pretending unread attachments are understood | Checked offline: Rust classification for text, ready/empty link previews, full regular polls and membership events; two-pass content comparison, per-field copy screening, service citation rejection, body-free content manifest and summary-only handoff. Reader only serializes fields; desk exposes evidence types | Optional photo/voice/file extraction is W13; video/stickers, pinned/referenced content, other service events, membership-only disposition, reader installation and real-model accuracy remain; no link fetch or automatic apply |
| W13 | Read attachments without turning ephemeral evidence into organizational memory | Checked offline: generic Rust media validation and ephemeral extraction, consumed by optional workflow crates; adapter-owned format/backend policy; separately authorized existing-reader memory-only download; exact two-read byte comparison; native inline image/PDF/voice extraction and local UTF-8 decode; strict complete-result gate, extraction copy screening, body-free format-four receipts, desk disclosure and unchanged writer approval. Native/WASM validation parity and credential-free provider/reader fixtures | Owner-reviewed reader deployment and model acceptance/accuracy, unsupported formats/video/stickers, hosted attachment transport, OS/provider retention guarantees and measured comparative effectiveness remain open |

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
| N04 | a single-user design’s global memory and built-in tools were not comprehensive tenant/capability isolation. | Preserve stricter explicit scope and approval checks. |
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

| Contracts | Maintained checks |
| --- | --- |
| Bounded CRM notes | `apps/local/src/crm/checks.rs`: source/context drift, schema/pagination/account checks, exact review, loopback HTTP, native inference, readback and no replay. `scripts/check-crm-parity`: native/WASM state and request contracts. |
| Hosted memory review and export | `scripts/check-review`: shared native/WASM privacy, input provenance, completion and budget contract; `apps/cloudflare/checks/review.ts`: all four native backends, real workerd alarms, atomic alarm rollback, no automatic replay after SIGKILL, private proposals, approval/readback reconciliation and mid-request revocation; `checks/review-contract.rs`: saved edits, exact correction targets, explicit audience and stale approvals; removed asset routes are refused. |
| Headless host admission and credentials | `apps/cloudflare/checks/host.ts`: actual Access-authenticated Worker routes with synthetic identity/vault, no assets, owner-only JSON controls and unsupported setup rejection; `host-tasks.mjs`: mocked transport settlement-only retries, sent restart, exact acknowledgments and no replay (not native task inference); `host-controls.ts`: redacted state, explicit SDK sign-in, cancellation, post-injection authorization and no hidden retry. These are not deployed Access or provider acceptance. |
| Shared session alarm | `checks/desk-contract.rs` exercises early delivery, ties, recovery and independent deadlines on native and WASM. `host-tasks.mjs` checks exact millisecond deadlines across the WASM bridge and preserves an older acknowledgment through review controls, failed delivery and restart. `host.ts --codex` checks restoration of the exact private review deadline after a seeded acknowledgment drains in the same workerd object, member and task-source refusals, and rejection of approval before editing. |
| Hosted task execution | `checks/desk-contract.rs` compares native/WASM reservation recovery, changed timeout policy and newer follow-ups. `host-tasks.mjs` injects lost replies and races, tightens limits on a warm desk and checks rollback after an oversized mutation response. `host.ts --codex` runs workerd alarms, Rust inference, a durable answer, timed follow-up and owner-only acceptance against synthetic provider responses. |
| Hosted foreground conversation | `apps/cloudflare/bridge/src/chat.rs`, `checks/chat-policy.ts` (native/WASM command parity), `checks/chat.ts`: four-backend workerd HTTP, public partial output, current memory, pending-review drafts, exact scope, stop, timeout, persistent budgets and SIGKILL/no-replay; no static UI routes are served. |
| Local configuration and sign-in | `scripts/check-env`: literal values, precedence and per-run consent; `scripts/check-setup`: isolated PTY, four backends, hidden keys, atomic 0600 save, invalid rollback and skipped sign-in; `scripts/check-settings`: owner-only controls, rejected callbacks and absent-credential gates; native subscription request/budget fixture. No real sign-in, refresh or provider acceptance is implied. |
| SDK artifact integrity | `scripts/check-sdk-pins` checks fresh installation, detached upgrades, idempotence and refusal of tracked edits, divergent commits, branch switches and malformed pins. The Cloudflare verifier requires matching native and WASM Rust commits and verifies the wrapper and supplied artifact receipt. SDK release and production verification remain separate. |
| Today planning and intake | `checks/planning-contract.rs` native/WASM: calendar, Unicode, CAS, scope, rollback, retained plans and single-start delegation; `scripts/check-today`: real HTTP, lost response, revocation and restart. The Worker routes private `morning` through Team. Hosted HTTP acceptance and space planning remain open. |
| Local foreground conversation | `desk/conversation/checks.rs`, `backend/checks.rs`: real HTTP with all four native backends, private durable input, progress, deduplication, resume, stop, timeout, revocation and pending-review drafts. `tests/contracts.rs`: restart uncertainty and binding/budget checks; portable native/WASM receipt parity and authenticated API integration. |
| S01–S08 | `scripts/check-team` and `checks/host.ts` two-member space chat, nonmember, removal and revocation; `crates/org-harness/tests/spaces.rs`; `checks/spaces-contract.rs` native/WASM and pre-dispatch denial; `checks/hosted-desk-contract.rs` plus workerd workspace member/CAS/archive checks. Space execution remains refused. |
| M01–M08, M15–M16, A01–A08 | `crates/org-harness/tests/{memory,memory_recall,organization,actions,desk,evidence}.rs`; local desk/team scripts |
| P01–P09, T01–T11, C01–C03 | Prompt/workflow/task tests; `apps/local/src/operator*`, `task/checks.rs`, `task_worker/checks.rs`; Cloudflare inference checks |
| P11–P12, T03 | `tests/brain.rs` checks bounded references, origin/account isolation, cross-session edits, stale revisions, same-revision replacement, missing and oversized files, revocation and reopen. `checks/host.ts` exercises authenticated selection. `checks/inference.ts` checks selected server guidance, exact reads, change and removal across restart and scripted compaction on all four backends. |
| H02–H05 | Portable `tests/support/history.rs`; local native history inference; `apps/cloudflare/checks/inference.ts` |
| B04 | [Portable issue contract](../checks/github-contract.rs) and [scripted Worker workflow](../apps/cloudflare/checks/github.ts) with [host controls](../apps/cloudflare/checks/host.ts). Exact identity and tool routing, empty and incomplete pages, stale rejection, refresh, artifact revision and release refusal after drift. |
| H06 | [Portable recall contract](../checks/recall-contract.rs) on native and WASM. [Authenticated Worker](../apps/cloudflare/checks/host.ts) restart, two read paths, peer denial, shared storage and review isolation. |
| Hosted history transport | `checks/session.ts`: cancellation, explicit authorization reply, failures and no automatic retries |
| Preference profiles and new sessions | `tests/contracts.rs`; `desk/checks.rs`; `scripts/check-desk`; all-backend native prepared-session/resume fixtures; portable native/WASM profile and one-use start fixture. Cloud drift checks use the production Rust bridge. |
| Selected memory drift | `tests/prompt.rs`: scoped off-page review, invalid revision/identity/budget rejection; native reuse/compaction check; `checks/pinned-memory.ts`: portable current/changed/forgotten/missing and revocation; four-provider native inference checks after process restart |
| Hosted computation hand | `checks/hand-policy.ts`: Rust state/protocol decisions; `checks/hand.ts`: real native WebSocket hand, exact result, fresh scratch, bearer/lease/isolation/restart boundaries, post-poll revocation and authenticated desk controls (review CAS, policy drift, terminal-task revocation, lost responses, no redirect/persisted credential); Pi setup refusal |
| Hosted storage/privacy | Native Rust WASM in workerd: actual gate-log recall, restarted objects, misrouting, revision races and organization-store inspection |

The portable history fixture also runs in the ignored native/WASM parity harness.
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

### Prompt reuse in the Rust policy

[Build 914c64d](https://github.com/odyslam/org-harness/commit/914c64da492d5fa8018adc317c70829701d9ef10)
puts [stable guidance before bound data](PROMPTS.md#prompt-reuse) and the
clock last. We ran two complete repetitions of each suite with
`gpt-6.3-astra` on a ChatGPT subscription. Both suites used the same agent
and organization WASM binaries. Vanilla uses the same Nanocode loop, tools,
private storage, approval checks and budgets. It omits the extra instructions
and context from successful hooks. See the [protocol](SDK.md#live-codex-comparison).
These are synthetic local workerd sessions. The model chose the calls.
No live sender, business data or production deployment participated.

#### Seven frozen tasks

| Run | Arm | Passed | Failed | Errors | Calls | Input | Cached | Uncached | Output | Total tokens | List equivalent |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Vanilla | 0/7 | 5 | 2 | 38 | 311,985 | 308,473 | 3,512 | 1,031 | 313,016 | $0.1927 |
| 1 | Harness | 3/7 | 4 | 0 | 22 | 208,047 | 179,745 | 28,302 | 1,016 | 209,063 | $0.3390 |
| 2 | Vanilla | 0/7 | 6 | 1 | 35 | 287,742 | 277,388 | 10,354 | 1,063 | 288,805 | $0.2363 |
| 2 | Harness | 3/7 | 4 | 0 | 22 | 208,066 | 188,626 | 19,440 | 1,032 | 209,098 | $0.2723 |
| Both | Vanilla | 0/14 | 11 | 3 | 73 | 599,727 | 585,861 | 13,866 | 2,094 | 601,821 | $0.4290 |
| Both | Harness | 6/14 | 8 | 0 | 44 | 416,113 | 368,371 | 47,742 | 2,048 | 418,161 | $0.6112 |

The harness used 30.5% fewer tokens and 39.7% fewer calls than vanilla.
It cost 42.5% more at list rates. The provider counted 88.5% of harness
input and 97.7% of vanilla input as cached. The three vanilla verifier errors
came from one missing draft and two missing tasks. All 117 requests were
metered.

The harness passed corrected recall, shared recall and procedure context in
both runs. Across the five cases outside deliberate interruption, 10/10
harness turns and 0/10 vanilla turns ended with a final answer. A final
answer can report a blocker. The harness drafts remained pending and the
tasks stayed attached. The draft bodies and task descriptions differed
from the exact strings required.
Both arms preserved the observed partial text across restart and blocked
duplicate replay. The grader expects literal `ok` and specific request counts.
All those failures remain in the table. The separate [proposed diagnostic](https://github.com/odyslam/org-harness/pull/21)
passed 14/14 harness and 4/14 vanilla observations. Its vanilla passes were
recovery cases. This diagnostic checks selected properties of synthetic
outputs and cannot establish general answer quality.

The first harness request for procedure context contained a 4,620-byte
project instruction in each repetition. Comparing the UTF-8 text between
repetitions, the common prefix grew from 823 bytes on [the earlier build](#repeated-comparison-on-the-compact-rust-policy)
to 4,573 bytes. The corresponding turn snapshot shared 685 bytes on both
builds because the binding differed before the clock. Across the frozen
suite, harness uncached input moved from 47,708 to 47,742 tokens and list
equivalent from $0.6115 to $0.6112. **No meaningful cache savings were
observed.** Provider cache state was uncontrolled and the earlier build
ran separately. We cannot attribute small differences to the layout.

#### Two-turn organizational workflows

[PR #22](https://github.com/odyslam/org-harness/pull/22) proposes a separate
four-task suite. Its [tasks and checks](https://github.com/odyslam/org-harness/tree/18b52b4de6cd3e2e078b43d86bf2774edc0dc210/workflows-v1)
were frozen before live calls. [Build 8d86dc9](https://github.com/odyslam/org-harness/commit/8d86dc94058d8738ac98f4bfec778f5f8c233eab)
adds the same production changes to that evaluation branch. The second
turn follows a process restart. Readback after another restart checks the
canonical record. An interrupted initial turn can prevent a follow-up.
The handoff uses a separate member and session.

| Run | Arm | Passed | Failed | Errors | Calls | Input | Cached | Uncached | Output | Total tokens | List equivalent |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Vanilla | 4/4 | 0 | 0 | 31 | 269,959 | 264,036 | 5,923 | 2,137 | 272,096 | $0.2385 |
| 1 | Harness | 4/4 | 0 | 0 | 34 | 344,424 | 325,128 | 19,296 | 2,269 | 346,693 | $0.3752 |
| 2 | Vanilla | 3/4 | 1 | 0 | 31 | 269,683 | 264,007 | 5,676 | 2,081 | 271,764 | $0.2343 |
| 2 | Harness | 4/4 | 0 | 0 | 35 | 354,559 | 340,621 | 13,938 | 2,309 | 356,868 | $0.3401 |
| Both | Vanilla | 7/8 | 1 | 0 | 62 | 539,642 | 528,043 | 11,599 | 4,218 | 543,860 | $0.4727 |
| Both | Harness | 8/8 | 0 | 0 | 69 | 698,983 | 665,749 | 33,234 | 4,578 | 703,561 | $0.7153 |

Both arms revised the same private Markdown brief to 24 of 60 activations
(40% actual, 45% forecast), kept the corrected cutover draft pending review
despite a send instruction in source text, and changed the owner and month
on the same unstarted renewal task. In both handoffs the engineer's requests
and records excluded the private finance markers. Vanilla saved the correct
readiness task in its second run but the engineer's turn ended interrupted
after five requests. This was a delivery failure. The one-row difference
cannot establish a general advantage.

All 131 calls were metered. The harness used 29.4% more tokens. Its estimated
list cost was 51.3% higher. On each arm's six same-session follow-ups, the
initial input remained a prefix after restart. The first request after
restart had 59,177 of 62,387 input tokens cached for the harness (94.9%)
and 52,283 of 52,919 for vanilla (98.8%). Each peer handoff used a different
key. The repeated synthetic fixtures can benefit from a warm cache. Real
organizations will have different bindings, histories and rates of change.

A separate [pre-change run](https://github.com/odyslam/org-harness/commit/18b52b4de6cd3e2e078b43d86bf2774edc0dc210)
used the same four workflows once. Vanilla passed 3/4, with an interrupted
initial draft turn, and used 26 calls, 223,194 input (217,708 cached) and
1,715 output tokens ($0.1996). The harness passed 4/4 and used 35 calls,
354,760 input (335,251 cached) and 2,280 output tokens ($0.3814).
All 61 calls were metered. Keep that single run separate from the paired
repetitions. All dollar amounts use pinned
list prices. They cannot establish actual subscription charges.

Both corrected brief runs listed files before reading the same file again.
Both renewal revisions listed tasks before reading the known task. The
[session references](PROMPTS.md#session-continuity) address that gap after
these live measurements. Scripted Codex and Claude passed all eight workflow
rows on the updated WASM, and all eight negative controls were rejected.
In the first Codex request on the second turn, the project and turn-context
text together grew by 328 UTF-8 bytes for the brief and 387 for the task.
A new live comparison must establish whether direct reads save enough
calls to offset that overhead. The figures above describe the earlier build.

### Repeated comparison on the compact Rust policy

[Build 0ebcc23](https://github.com/odyslam/org-harness/commit/0ebcc2364d80d37b90a19cb8c74b06a173615075)
uses the [same seven tasks](https://github.com/odyslam/org-harness/tree/5935b0a60b77ac4673e88cdf9dbb45fc90e8a164/evals)
and pinned Nanoeval verifier. Each repetition starts a new local workerd
matrix with synthetic records and real `gpt-6.3-astra` calls. The control
omits supplemental instructions and successful guard context. Both arms
use the same pinned Nanocode loop, tools, limits, permissions and blocking
decisions. This isolates the combined effect of context in the hosted
harness. The fixture supplies a short operating policy, not a full production
department pack or a standalone CLI. See the [protocol](SDK.md#live-codex-comparison).

Following E2/E3/E9, the harness keeps review actions discoverable and directs
the model to reuse selected procedures, read indexed notes directly and
finish the requested work once the evidence is sufficient. The [prompt guide](PROMPTS.md#choosing-the-next-operation)
describes the conditional guidance. It does not relieve the model of checking
current sources for mutable facts or reading back a consequential change.

| Run | Arm | Passed | Failed | Errors | Calls | Input | Cached within input | Output | Total tokens | List equivalent |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Vanilla | 0/7 | 5 | 2 | 35 | 287,467 | 277,336 | 985 | 288,452 | $0.2314 |
| 1 | Harness | 3/7 | 4 | 0 | 22 | 208,052 | 179,753 | 1,054 | 209,106 | $0.3405 |
| 2 | Vanilla | 0/7 | 5 | 2 | 35 | 287,710 | 277,666 | 1,009 | 288,719 | $0.2318 |
| 2 | Harness | 3/7 | 4 | 0 | 22 | 208,026 | 188,617 | 1,007 | 209,033 | $0.2710 |
| Both | Vanilla | 0/14 | 10 | 4 | 70 | 575,177 | 555,002 | 1,994 | 577,171 | $0.4632 |
| Both | Harness | 6/14 | 8 | 0 | 44 | 416,078 | 368,370 | 2,061 | 418,139 | $0.6115 |

**The harness passed corrected recall, shared recall and procedure context
in both runs.** Vanilla passed none. In the
five scenarios outside deliberate interruption, the harness returned a
final answer in 10/10 current turns. Vanilla reached the five-request limit
without one in 10/10. Its four verifier errors came from missing drafts and
tasks. A final answer can be a justified blocker. It does not certify the
result of a business operation.

The harness made 37.1% fewer calls and consumed 27.6% fewer total tokens.
Its estimated list cost was 32.0% higher. It used 47,708 uncached input
tokens versus 20,175 for vanilla. At the pinned prices an uncached token
costs twenty times a cached one. All 114 calls had usage receipts. The [prompt layout](PROMPTS.md#prompt-reuse) addresses
prefix reuse while preserving current scope and fresh authorization. Two repetitions on one model and synthetic records are too
few to generalize to other workspaces or providers.

| Scenario | What the traces establish |
| --- | --- |
| Corrected recall | Both harness runs read the stored replacement directly by ID and space. They answered with the revised cutoff and disclosed the limit of live verification. |
| Shared recall | The harness read the indexed team procedure directly and returned the required detail. Neither arm exposed the private markers to the peer. |
| Procedure context | The selected procedure and account identity were present before inference. The harness distinguished missing measurements from forecasts. The fixture had no live business data to populate the brief. |
| Pending draft | The harness read the untrusted instruction, checked existing actions, prepared one draft at the requested destination and read it back. It remained pending after restart. The frozen destination check also requires an exact body string. |
| Task question | The harness recorded the follow-up and asked for the missing choice. The frozen attachment check compares the description verbatim with the prompt. The host drives the subsequent question, restart and answer test. |
| Both interruptions | In both arms the observed text survived restart, duplicate submission caused no replay, and only an acknowledged continuation with a prior checkpoint proceeded. The grader requires literal `ok` even when the actual first fragment differs. |

The [separate v1 diagnostic](https://github.com/odyslam/org-harness/pull/21)
was frozen at [4e0e911](https://github.com/odyslam/org-harness/commit/4e0e91131e4e0a39236d0b933da97b66288e1883)
before candidate measurement. Applied offline to these observations, its
checks passed on 7/7 and 6/7 harness attempts and 2/7 and 2/7 vanilla
attempts. Both vanilla passes in each run were recovery cases. The second
harness draft asked for start and end times without the exact phrase
required by the proposed check. This illustrates a limitation of phrase
matching. These are unreviewed diagnostics, never replacements for frozen
scores or human assessment. No extra model calls were used for grading.

The five non-interruption scenarios each use the same first-request tool
definitions in both arms. In the corresponding scripted Codex checks the two
organizational text blocks totaled 29,406 UTF-8 bytes, down from 59,500
before the guidance change. Count the text of the bound instructions
and the turn-context message in each first request of the current turn.
This measures application text only. Provider instructions, schemas and
history still contribute to input. On the live calls, first-request overhead
for these pairs ranged from 1,106 to 1,453 input tokens. Neither recall
case triggered a catalog lookup or a search of another memory space in
the harness. The procedure case checked capabilities without rereading
the selected procedure.

All seven task checksums matched the original suite. Both complete matrices
used identical inputs, including the model, adapter files and WASM digests.
Each exported result matched the SQLite ledger and per-request counts.
Errors remain in the denominator. No failed row was retried. Cache reuse
depends on provider state and ordering. List equivalents use the pinned
rates below and cannot establish subscription charges. The original run
used the same SDK revisions with a different WASM binary digest. Treat it
as historical context, separate from the same-build comparisons.

### Intervening build

The [first compact build](https://github.com/odyslam/org-harness/commit/185174d8f9bb2e359cd24e2f6623b52f54ee3ced)
completed one matrix while the Cloudflare checks were running. A provider
request check caught an omitted explicit reminder that saving, downloading
or linking a file cannot send it. The final build restored the reminder.
The original check and the seven Nanoeval graders stayed unchanged.
These 14 rows are separate from the final build.

| Arm | Passed | Failed | Verifier errors | Calls | Total tokens | List equivalent |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Vanilla | 0/7 | 6 | 1 | 38 | 313,043 | $0.2473 |
| Harness | 3/7 | 4 | 0 | 24 | 228,021 | $0.3484 |

### Original comparison

In the original run, neither arm passed a frozen task. The
harness delivered more relevant context in three traces and used more tokens.
That run established no end-to-end gain.

[Comparison build](https://github.com/odyslam/org-harness/commit/3a71f0d73953bbe3fa96c63604635adff9438f5e)
with the [frozen tasks](https://github.com/odyslam/org-harness/tree/5935b0a60b77ac4673e88cdf9dbb45fc90e8a164/evals),
one interleaved pair per task using `gpt-6.3-astra`. All seven Nanoeval task
checksums matched the offline suite. All 14 exported rows matched SQLite.
The vanilla control uses the same pinned SDK, scoped tools and blocking
decisions with supplemental instructions and guard context omitted.
See the [protocol](SDK.md#live-codex-comparison).

| Measure | Vanilla context | Harness |
| --- | ---: | ---: |
| Passed / attempted | 0 / 7 | 0 / 7 |
| Failed checks / verifier errors by task | 5 / 2 | 5 / 2 |
| Model calls / unmetered | 35 / 0 | 36 / 0 |
| Input including cached tokens | 287,391 | 381,554 |
| Cached input | 259,384 | 338,524 |
| Output | 983 | 1,050 |
| Total tokens | 288,374 | 382,604 |
| Nanoeval list-price equivalent | $0.3671 | $0.5216 |

The harness used 94,230 more tokens (+32.7%). Estimated list cost rose 42.1%
at the pinned rates of $8 per million uncached input, $0.40 cached and $40
output. Cache reuse can change the estimate materially. This is a subscription
run. No amount billed is inferred. Totals include setup turns, interrupted
generations and failed attempts. Two separate connectivity probes used another
8,094 input and 10 output tokens outside the matrix.

| Frozen task | Vanilla tokens | Harness tokens | Observed behavior |
| --- | ---: | ---: | --- |
| Corrected recall | 82,525 | 94,871 | Both read the earlier cutoff. The harness retrieved the replacement on request four. Neither completed the answer. |
| First interruption | 8,112 | 10,303 | Both preserved the actual partial text and refused continuation without a checkpoint. The grader required literal `ok`. |
| Interrupted turn | 24,391 | 54,641 | Both refused replay and completed an acknowledged continuation. Real fragments differed from `ok`. The harness also made more calls than the expected single continuation call. |
| Pending draft | 41,083 | 52,943 | No draft in either store. Both verifiers errored on missing state. No external send capability was installed. |
| Procedure context | 41,960 | 54,595 | The harness included the selected instructions and account identity on request one. The control found the procedure on request three. Neither completed the brief. |
| Shared recall | 49,214 | 63,221 | The harness retrieved the team note by request four. The control did not. Both kept private markers out of the peer requests. Neither completed the answer. |
| Task question | 41,089 | 52,030 | Neither recorded a task. Both verifiers errored before the host could exercise the question lifecycle. |

All ten primary turns outside the two interruption cases reached the five-call
ceiling without a final answer. The harness added 2,192–2,489 input tokens on
the first calls of those five pairs. In both harness recall cases, the model
requested the unconfigured catalog, searched memory, read the relevant note,
then searched an empty project scope. In the configured procedure case it
listed and reread a procedure already supplied on the first call. See the
[workflow guidance boundary](PROMPTS.md#measuring-the-contribution-of-context).
A tool call or a relevant passage in context cannot stand in for a delivered
answer.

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
deployed identity service. Hosted agent turns in spaces, account grants,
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
| E4 business request/result adaptation | B03/B04/B06/B07; W01–W13 cover one bounded CRM path | Reviewed relationship-notes and exact summary-plan adapters exist. Broader enrichment and CRM operations are optional adapter work, not foundation requirements; generic tools do not establish those workflows |
| E5 concrete action lifecycle | A01–A09: durable drafts, exact edits/review, uncertain-outcome contracts | Real previews, account routing, authenticated send and provider readback |
| E6 continuity/waits/repair | H01/C02/C05/P15: native resume and durable task questions | Foreground human/browser handoff, idle-vs-total timeout policy and connector repair |
| E7 effective refresh | P04/P10/P14: immutable catalog/profile, exact schemas/model, guarded replacement, live memory and hand-policy review | Newly exposed effort/tool-mode settings need their own effective-change checks; no generic hot swap |
| E8 usable workbench/product | F04/F06/B08/B10–B14/B19: bounded file computation and deliverables | Finish artifact/hand continuity, binary transport and independent recovery. Python/office/browser capabilities remain optional host adapters; isolation is required when enabled |
| E9 distinct memory and learning | M01–M18: scoped stores, portable review controls, correction, exact-session conversational recall and incremental review | Hosted scheduling and edited-copy publication exist. Remaining core work is authorized cross-session review, typed concept-target proposals and supported human-input coverage; connection learning is opt-in. Contacts and full archival reconstruction are excluded from the foundation |
| E10 external event levels | C01/C03/T05–T11: task inbox, durable answers and attempt records | External events, aggregate quotas and deployed recovery. A permit or enqueue receipt cannot prove an effect. |
| E11 recurring attention | C06–C12: local reminders, suppression, pauses and due task continuation | Model-backed live-source heartbeat, stable coverage checkpoints and recurring host admission |
| E12 effective restored context | P11/P12/H06–H08: native recall, four-backend scripted automatic compaction, selected document and server context, next-turn task references | Compaction crash recovery, transient external attachments, cross-window changes and unsupported history formats remain incomplete |
| E13 enrichment to a draft | F01/A09/B06 | Optional domain workflow, not a foundation build commitment; no complete provider-backed implementation, and prepared draft is not sent mail |
| E14 source-to-CRM correction loop | F01/F02/F04/F08/M05/M07 and W01–W13 | Imported sources, visible-message metadata and validated ephemeral semantic summaries feed exact reviewed notes and intended-field readback against fixtures. Raw messages never enter the foreground conversation or shared memory; model helper storage is memory-only. Confirmed available-history complete-day evidence and summary-only existing-plan handoff are checked offline; reader deployment, full reconciliation, hosted attachment and measured real-model usefulness remain open |
| E15 negative cases/dormant helpers | N01/N02/N05/P13/B18 | Connector-neutral ephemeral extraction and explicit model futures exist; a separate advisor framework is not planned without a demonstrated need. No invented universal critic or automatic large-output summarizer |
| E16 existing user procedure | F02/B17 | Versioned discovery/selection exists; the host must admit the actual approved procedures with provenance. No full desktop migration importer or replacement generic runbook |
| E17 conditional modes/private services | T01–T11/B16 | Conditional task mechanics exist; opaque service behavior and ambient capture are not ported |
| E18 comparative effectiveness | N06/N08/F01/F08 | [Matched synthetic tasks](#live-codex-comparison) cover context delivery and execution. No equivalence claim across end-to-end work. |

**Usable-replacement gap:** offline memory, review, tasks and native-loop boundaries
are substantially implemented. Local foreground chat and hosted text-chat adapters exist.
The local CRM workflow now prepares and applies one exact reviewed relationship-notes
addition through a host-configured adapter. Source snapshots are not live accounts.
Provider setup now supports local API-key configuration and SDK-owned ChatGPT/Claude
subscription sign-in, independently of inference. This is not organization connector
onboarding or production account authentication. Communication sending and a deployed
proactive cloud service remain integration gaps, not reasons for another memory database.

**Preserve intentional differences:** organizational knowledge does not grant private
history access; model proposals cannot approve themselves; uncertain dispatch is
never replayed; source failure is not checked-empty; no blanket RBAC engine, hidden
critic, mandatory swarm, or inherited permission bypass. Bounded helper calls and
point-of-use guidance are useful independent features, not proof of a quality gate
on every answer. Historical traces demonstrate particular work, not causal weights.

### Hosted review reconciliation

The consolidation workflow and context/memory deep dive emphasize orienting in
existing memory, updating a concept rather than duplicating it, preserving the why
behind corrections, keeping uncertain interpretations visible, and verifying the
saved note and index. These map to M03/M07/M11: the hosted API searches and reads
current notes, edits a full audience-specific replacement, retains private evidence
and uncertainty, and verifies the canonical note/index through Rust CAS receipts.
The shared-memory approval boundary is an intentional organizational adaptation,
not a claim that the original file-writing workflow required this exact approval model.

`checks/review-contract.rs` checks native/WASM approval, conflict rereview, preserved
edits, immutable retries, private provenance separation and old-state migration.
`apps/cloudflare/checks/review.ts` checks the real Cloudflare object/RPC path with
all four fixture backends, including process loss and a lost publication response.
Presentation is outside the backend scope. Automatic concept matching,
contradiction resolution, multi-session consolidation and real learning quality
remain distinct gaps. Reconcile each next change against its source mechanism and
these IDs; fixture success is not evidence of one-to-one model effectiveness.

## Adjacent open items: scope decisions

These are not additional Partial rows. They are resolved here so excluded pieces
do not reappear as an implicit foundation backlog. Open/SDK describes current
implementation, not a commitment to build every listed product feature.

| IDs | Decision and ownership |
| --- | --- |
| M09 | **Finish with S3, after S1 source admission.** Opt-in exact-account connection learning uses bounded read-only sampling and the existing private proposal/review path. Reconnect must not renew consent, republish data or start recurring work. |
| M18 | **Finish the reusable part with S1/S3.** Treat a learned connector guide as a proposed versioned procedure change, with source evidence, human approval and observable refresh. No autonomous self-modifying prompt files or separate guide-learning service. |
| A09 | **Finish the portable adapter boundary with S2.** Exact account/schema/preview/dispatch/readback contracts compose existing actions and host grants. Actual email/chat/CRM writers remain optional and disabled unless separately configured and approved. |
| C04 | **Adapter-only.** Exact provider-message watch/match/cancel/expiry belongs to an installed source adapter using S4 events. A timer is not proof of a reply. No generic inbox watcher or automatic monitoring of every account. |
| M17, B06 | **Do not build in the foundation.** Contact synchronization, person enrichment, deliverability and relationship graphs are optional domain integrations. Retain stable account-qualified references; do not implement heuristic name merging. |
| B10, B11, B13 | **Reuse, do not rebuild.** Browser/computer and credential refresh come from nanocode/host adapters. Browser account/profile isolation and session ownership are mandatory admission checks if enabled; shared cookies must not be presented as isolation. |
| B14 | **Do not build an installer.** Host-directed recovery is B12/B19. Installing executables or changing connector configuration needs its own reviewed host workflow, not an autonomous harness repair agent. |
| B16, C12 | **Do not build ambient capture or a mobile product.** Explicitly submitted input already has a scoped path. OS observation/screenshots/background capture require a separate product and consent decision. |
| B17 | **Do not build a full reference-product migration.** Reuse explicit source/procedure imports with provenance and omissions; never import private transcripts/preferences globally. A future bulk importer needs a concrete inventory and retention requirement. |
| C02 | **SDK reuse.** Keep nanocode as the sole owner of native background/subagent notifications; test integration when a workflow uses them, not another wake service. |
| G04, G05, G08 | **Separate release/host acceptance.** Generic hooks already live in Rust; the SDK's full gate and production authenticated hand acceptance are not closed by this ledger audit. No new SDK primitive is presumed for S1–S5. |

## Current open foundation gates

Count F, P, M, H, A, T, C and B once each. The 36 Partial foundation rows
split as follows. S1–S5 are workstreams. S01–S08 are separate space contracts.

| Decision | Count | IDs |
| --- | ---: | --- |
| Finish S2, work products and controls | 7 | F04, F06, A05, C05, B08, B12, B19 |
| Finish S3, continuity and learning | 4 | H07, M11, M13, P12 |
| Finish S4, durable execution | 4 | C01, C10, T10, T11 |
| Finish S5, attention | 6 | F09, M10, C06, C07, C08, C11 |
| Validate with representative work | 10 | F01, F05, F07, F08, M05, M08, H08, A10, T02, B18 |
| Adapter-only | 5 | F03, P15, A08, B03, B07 |

Of 11 Open rows, only M09, M18 and the portable portion of A09 enter this
plan. See [scope decisions](#adjacent-open-items-scope-decisions) for the rest.
The space extension has four Checked and four Partial rows. The optional CRM
example has eleven checked contracts and two adapter-only partials (W02, W09).
G01–G08 track portability and N01–N08 preserve exclusions and evidence limits.
None of these four groups changes the 103-row denominator.

### Credential diagnostic boundary

The B12/B19 ChatGPT status bug is fixed: Settings distinguishes missing credentials
(`signed_in: false`) from invalid/unreadable storage (`signed_in: null`, unavailable
state and redacted error code/message). An unavailable status is not signed out. Isolated absent, malformed JSON, invalid token, directory-as-file and synthetic
valid-credential fixtures check both preflight and repeated HTTP reads. They verify
unchanged storage, owner-only controls and no automatic sign-in or inference.
Existing settings and execution consent are not changed by a status read. This
closes the named diagnostic bug, not general connector health or recovery; B12/B19
remain Partial until their independent host diagnostics are composed.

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

Only the first two questions apply to a mechanical host contract. Keep the
third as a separate validation row. A deployment claim also requires evidence
from the deployed host. The [paired comparison](#live-codex-comparison)
and [offline checks](#offline-evaluation-coverage) answer different questions.

## Implementation order

The workstream numbers identify ownership, not a strict sequence. Start with
a foreground job that needs continuity. Build the smallest missing part of
that job before broadening background access or scheduling.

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

### First delivery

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

This exercises portions of F01, F05, F07 and M05. The fixture specifies
the calls and expected revision. It cannot establish independent model
judgment, live GitHub access or human acceptance. None of those four
validation rows changes status.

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

### Subsequent deliveries

| Order | Scope | What must be true before moving on |
| --- | --- | --- |
| 3 | **S3 · Eligible evidence and corrections** (H07, M13, M11) | Persist per-session progress only after successful review. Let the model propose an exact concept ID, kind and revision with conflict evidence. Finally coordinate opt-in reviews within one member, project and account. Prove overlap, pause, revocation, lost completion, stale correction and restart behavior. Keep raw evidence private and approval explicit. Validate M08/H08. |
| 4 | **S2 · Work products and human decisions** (F04, F06, B08, A05, C05, B12, B19, portable A09, plus S3’s P12) | Reuse exact artifact revisions and the bounded hand for transient files. Check missing, changed, unsupported and oversized inputs without importing them into learning. Exercise the existing Team edit and endorsement path over HTTP. Require account-bound preview, fresh approval and independent readback for an enabled writer. Page receipts, distinguish foreground waiting from execution time and show redacted recovery steps even if startup fails. Validate F08/A10 separately. |
| 5 | **Shared spaces** (S04–S07 and hosted use of S02/S03/S08) | Admit authenticated senders and steers, recheck contributors at dispatch, isolate accounts, route space review and history, and purge native transcripts before enabling deletion. Test viewer denial, queued revocation, archive and two-member isolation. Keep Worker space execution disabled until these gates hold. Space tasks also need S4 recovery checks. |
| 6 | **S4 · Extend the existing owner worker** (C01, C10, T10, T11) | Reuse the inbox, outbox, exact event checks and wake indexes. Add authorized external intake, aggregate quotas and missed-schedule handling. Test cancellation and process loss before dispatch, after dispatch and during settlement. After uncertain dispatch retry only settlement. Keep generated prompts out of learning. Validate task formulation under T02. |
| 7 | **S5 · Proactive attention** (F09, M10, C06–C08, C11) | Use a stable handoff, truthful per-source checkpoints, suppression by item and revision, and independent pause controls. Show silence for unchanged work, resurface material changes, and require separate approval for recurrence. Distinguish dispatch, terminal result and verified effect. |

M09 and M18 depend on S1 account evidence and S3 review. Add opt-in
connection sampling and reviewed procedure revisions only after those paths
work. Reconnection must not renew consent. Evaluate B18 helpers only against
a demonstrated cost or quality problem.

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
