# Carried nanocode-ts patches

`scripts/bootstrap-cloudflare` applies these patches in order to `.deps/nanocode-ts`.
`scripts/verify-cloudflare-sdk` requires a clean tree equal to `nanocode-ts.rev`
plus these patches. The agent receipt records the resulting tree as
`nanocode_ts_tree`. When upstream carries the change, update the pin and remove
the patch.

## SQLite lockfile

`0001-lock-rusqlite-0.41.patch` updates the nanocode-ts `Cargo.lock` for the
carried nanocode SQLite update (RUSTSEC-2026-0459, CVE-2026-119375). Without it,
the locked agent build refuses the patched SDK. The changed SQLite packages are
native-only; the WASM agent must still be rebuilt with a matching tree receipt.

## Codex subscription transport

`0002-codex-subscription-https.patch` exposes the Rust SDK's existing
`ResponsesTransport::Https` with `ResponsesHistory::FullReplay` through
`codex_options.subscription_https`. The default subscription path stays on
WebSockets. The hosted harness opts into HTTPS because its native dispatch
reservation needs the request length before sending. The pinned socket admission
hook only receives origin and subagent. No model wire format, sign-in, relay,
memory or approval logic lives in this patch. Rebuild the agent after applying it.

## Cloudflare sessions

`0003-guarded-sessions.patch` carries the package exports, Cloudflare modules
and Plans changes from [upstream proposal #347](https://github.com/nanocodexyz/nanocode-ts/pull/347).
The pinned wrapper already has the loop guard bridge and the previous patch
supplies Codex HTTPS. The application imports the SDK package directly.
Remove this patch when both SDK pins provide the same interfaces and pass the
private recovery, approval, revocation and native/WASM checks.
