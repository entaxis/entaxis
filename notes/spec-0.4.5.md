# Entaxis Spec 0.4.5 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.5/entaxis-spec-0.4.5-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.5/entaxis-spec-0.4.5-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.5-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.5-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.5-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.4

- **Request-scoped masked `Secret` / `Secret?` inputs in served Wasm/CirVm builds:**
  - Served `cir/*` builds now accept standalone `Secret` and `Secret?` operation inputs across
    default JSON requests, query strings, and custom route `body`/`header`/`query` bindings, as
    well as local operation `let`s, helper function `Secret` parameters, and local `secret(...)` /
    `secret_octets(...)` / `hmac_verify(...)` / `digest(...)` expressions (unblocking API-key,
    OpenRouter, and Slack Socket Mode services directly on `entaxis-host`).
  - Inputs are wrapped immediately as masked `secret` values before `V2_Step`; literal `"<secret>"`
    is cleanly refused with `400 bad-input`; non-string values are refused without echoing input;
    persisted `state`, system `param`, system `let`, `event`, `instance`, `answer`
    (`secret-in-answer`), and nested secrets remain strictly refused.
- **New `spec-check` static-fault catches & model metadata:**
  - `#[domain(<name>)]` on systems validated against declared domains (`unknown-domain`) and
    exported as `System.domain` in `spec model --v2`.
  - Duplicate match arms refused (`unreachable-arm`), subsumed numeric/duplicate `require` guards
    refused (`unreachable-refusal`), unknown delivery `with` inputs refused (`unknown-input`),
    unknown `linked.<port>.<field>` reads refused (`unknown-field`, honoring `#[cardinality(many)]`
    and port `with` bindings/queries), literal keys on enum-keyed `Map<Enum, V>` validated across
    indexing/field reads/`has`/`put`/`get`/`delete`, and rolling deploys with `any_time: true` and
    `replicas <= unavailable` refused (`bad-deploy`).
- **Lowering & runtime improvements:**
  - Lowered `#[in_service(...)]` to gate offered guarantees while keeping a system's own
    invariants unconditional (`docs/systems-n.md` §6.12).
  - Fixed `--entry program` follow-up lowering (`st{number}` step state, single follow-up per
    command matching `spec-sim`, and `V2_DeliveryRows` result/events + emitted event merging).
  - Sound inherited-case verdict reuse (`kept-mark`, emitting `"reused_from"` in JSON reports) and
    eager release of each project's `V2` simulation `Unit` as soon as its last case completes to
    reduce multi-project `spec test` peak memory.

## Verification

- Built reproducibly from private `entaxis/spec` tag `v0.4.5` on Linux x86-64 musl.
- Zero private-text findings across binary, docs, examples, and notices.
- Archive SHA-256 recorded in `entaxis-spec-0.4.5-x86_64-unknown-linux-musl.tar.gz.sha256`.

- Archive SHA-256: `8e5ff950880b78a9e28b7a3c483a9d488709e95b9d35ee0227052feeb7eaff89`
