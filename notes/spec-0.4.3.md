# Entaxis Spec 0.4.3 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.3/entaxis-spec-0.4.3-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.3/entaxis-spec-0.4.3-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.3-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.3-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.3-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.2

- Full live `entaxis-wasm/12` `caller_verify` enforcement in served `Api` builds: strict
  host-mapped `"$caller"` verification, `#[caller(Claims)]` required fields, field types, and
  `#[rules(...)]` enforced before `#[callers]` and before body parsing (`401` before `400`/`403`,
  zero guard text), two-layer `#[from_caller]` anti-spoofing, and `401` on default `list`/`show`
  routes for `#[caller]` systems.
- Hardened local deterministic imports: `verify(alg, jwk, octets, sig)` via `entaxis/crypto/3`
  (ES256, EdDSA with small-order public-key rejection, RS256 >=2048 bits, non-trapping) and
  `recurrence_next(cron, after, zone)` via `entaxis/time/1` (pure-`std` 5-field cron + RFC 8536
  TZif time zones, non-trapping, accepting `int`/`nat`/`dec`/`num`/`text`).
- Served `Api` route bindings (`status`, `{in.*}` path inputs, `header`, `query`, plain-JSON
  `body`), query `#[observes({ ... })]`, `#[then(follow_up)]` atomic rollback, single-unit
  `placement` with `unit.view`, and `reach::of_served` unused-system pruning.
- `K3` allocating reactions (`#[allocate]` with `#[on]`), `create_each` atomic keyed creates with
  `collision` rollback in the simulator (and explicit `unsupported-construct` refusal in served
  builds until lowered), `result.guard == "missing"` on missing keyed-part allocation refusals,
  and step `call` envelope (`{actor, on_behalf_of, reason, corr}`).
- `spec model --instances-jsonl`, `spec test --jobs <N>` / `--case-timeout-ms <ms>` /
  `duration_ms` in `--json`, shared run-independent struct records across scenarios, and
  `systems 2 pure` / `systems 2 core` strict-profile aliases (`adr-0417`).
- Pinned `entaxis-host` at `93a4fe2dc03ca85370059cbfab15f3454af20d47` (PostgreSQL TLS +
  SCRAM-SHA-256-PLUS + `leaseMs`, Redis `leaseMs` + `supervise`, `entaxis-host-run pack` scratch
  OCI image, `adr-0410` `V6`/`V9`/`V12`).

## Scope notes

- This public distribution ships the six commands listed above (`build`, `check`, `install`,
  `model`, `read`, `sim`) without the native compiler targets.
- Calls with keys in the call description and signed text token verification in scenarios are not
  part of this release.

## License

The released artifacts are licensed under Apache License 2.0. The archive includes the license
and third-party notices. The compiler source is not published.

## Compiler revision and archive SHA-256

```text
d3d74e3cf75481bdf61184e15c847ce89a73d79b  compiler
d86e3b0149d3136164e248ae4f3c062157d290f47c11b44adaf4b0394791d020  entaxis-spec-0.4.3-x86_64-unknown-linux-musl.tar.gz
```
