# Entaxis Spec 0.4.6 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.6/entaxis-spec-0.4.6-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.6/entaxis-spec-0.4.6-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.6-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.6-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.6-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.5

- **Mounted `Secret` params (H2), `entaxis.secrets` positions (H3), and served `random_bytes` (`entaxis-wasm/10`):**
  - Standalone `Secret` / `Secret?` system params are loaded once at start from mounted `0600` files via `param_value` (declared `"secret": true` in `entaxis.requires` and excluded from persisted records).
  - Served builds emit the `entaxis.secrets` custom section (`param_value: ["output.content"]`, `random_bytes: ["output.value"]`, `http_request_start: ["input.headers"]`) so host records and fd 2 mask declared secret positions regardless of binding settings.
  - Served builds now allow `boundary::random_bytes` (`entropy`) with `Secret` answers wrapped via `V2_Secret`.
- **Opt-in HTTP Server-Sent Events streaming (`entaxis-wasm/14`):**
  - `Api api { events: true; }` serves `GET /_events` (`text/event-stream`) with live committed-event push, a 128-event ring buffer, `Last-Event-ID` resume, and automatic slow-client disconnect without blocking other requests.
- **Native production served `Api` parity (`#1`–`#42`):**
  - **Atomic per-principal durable `Idempotency-Key` (`#12`):** mutating HTTP requests carrying `Idempotency-Key` stage `#idem:<sha256(principal, method, target, key)>` atomically inside the same `RecordStore` `rec_commit` batch as instance writes; matching retries replay byte-identical responses across process restarts, and altered bodies return `409 idempotency-conflict`.
  - **Native keyed-part dispatch through parent compositions (`#13`):** served `Api` routes and `spec routes` resolve unique keyed child part seats inside a single parent composition with live `V2_Carry`, `link`, `create_each`, and native `#[allocate]` UUID generation (`V2_AllocKey`).
  - **Custom wire envelopes & operation-scoped caller grants (`#21`, `#22`, `#23`):** `Api { no_route: "..." }` customizes 404 route-miss bodies; `answer.refusal.unauthenticated` adds whole-body 401 overrides beside `not_granted`; verified JWTs carrying an optional `"target"` claim enforce early `403 not-granted` before body parsing, allocation, or writes.
  - **Full `systems 2` composition & simulator fixes:** dotted qualified route targets (`#1`), `linked.<port>.{params,let,parts,state}.<field>` (`#2`), `#[then(..)]` in parts (`#3a`), served `#[allocate]` (`#3b`/`#26`) & unexposed `#[over]` queries (`#3c`), inherited `create_each` rules + CIR validity + `unchecked` internal caller dispatch (`#5`/`#27`/`#42`), `spec derive --max-combinations <N>` (`#7`), `spec sim --member --fail-fast` including `--final-state` (`#19`), concrete `List`/`Map` type inference for `map()`, `map_values()`, `default(T?, []/{})`, `keys()`, and `values()` (`#20`/`#35`), and inherited `#[breaks(...)]` negative scenarios (`#32`).
- **Updated `entaxis-host` pin (`ceabf67bcff5c73635226a12f86321401d074a0e`):**
  - Includes single-leg RFC 4733 DTMF tap with dynamic PT mirroring (`#24/#24b`), per-leg opt-in `symmetricNat` WireGuard RTP latching with `endpoint-learning: delayed` across both `media_accept` and deferred paired `offer` (`#31`), combined native media + exposed verified VPN SIP datagram admission (`#33`), and `media_play`/`media_play_stop` stale `played` queue purging (`#43`).

## Checksums

```text
3cbeaf502033ca3f41476ec8d722ba6204867fed  compiler
ab64b19695ff5e01ef5f8aeb5653262738f5e87ee37801099c046e60eb063cd6  bin/spec
f4c9dc81ecf6cdcf24a66e06826b99e27aa1d1ef0760961281d50f8282509ff5  entaxis-spec-0.4.6-x86_64-unknown-linux-musl.tar.gz
```
