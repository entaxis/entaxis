# Entaxis Spec 0.4.4 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.4/entaxis-spec-0.4.4-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.4/entaxis-spec-0.4.4-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.4-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.4-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.4-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.3

- **Major simulation, exploration, checking & memory speedups:**
  - Sound per-instance rule & measure caching (`ReadDeps` + COW `Fields(Arc<BTreeMap<...>>)` with
    O(1) `ptr_eq`, short-form/whole-part/keyed-part/multi-level `Root::Parts` resolution — up to
    `96×` faster invariant rules and `65×` faster measures).
  - Parallel per-BFS-depth `graph::build` with worker-side `key()`/`size()` and single-node
    command parallelism (`8.7×` faster temporal property exploration).
  - Unified cross-project `spec test -j N` case queue (longest-first by scenario steps) running
    concurrently alongside the full `-j N` property lane, plus parallel unit discovery/checking
    for `spec test` and `spec test --list`, parallel `warm_parse_parallel` in
    `unit_of::declaring`, zero-copy `AstSlot::Shared` (eliminating AST deep-cloning), and
    `clear_parse_cache()` freeing syntax trees before simulation begins.
- **Served `Api` HTTP auth, input & privacy hardening:**
  - Strict refusal ordering: proof (`401`) → `#[callers]` grant (`403`) → header/query/body
    bindings (`400`), honoring custom route `status` and `answer: {refusal: ...}` forms on early
    `401`/`403` refusals with zero guard text.
  - Missing required `Authorization`/`Proxy-Authorization` bound headers return `401`; other
    missing required headers return `400`; optional `T?` headers and omitted optional JSON body
    fields bind to `null`; `Cookie` header binds via `http_try_receive`'s `cookies` map.
  - Typed scalar coercion (`Int`/`Nat`/`Bool`/`Number`/`Decimal`/`decimal` with alias unwrapping,
    `2^63` overflow caught as `400`, broken `%xx` query escapes refused as `400`) across `header`,
    `query`, and `body` routes, plus `List<T>` item checking and `64`-byte truncation on unknown
    JSON body member names (`400`).
  - Suppressed stdout state-trace lines in served `Api` programs across normal flush (`served.rs`),
    restart timed catch-up (`persist.rs`), and retries (`again.rs`), and preserved verified
    `api::CALLER` across concurrent store-clash retries (`V2_Arrival`/`V2_AgainSteps`).
  - Additive store evolution (`fieldShapes`), `verify` record/map + JSON-text JWK parity in both
    simulator and Wasm, and surfacing run errors in `derived:` measures identically to `of:`.
- **Lowering completeness:**
  - Lowered `create_each` atomic keyed creates (`V2_CreateEach`) with 2-pass collision pre-check
    and full rollback in served and scenario builds.
  - Retained `V2_Find`/`V2_Carry`/`V2_CkAt`/`V2_Transition` across `cir::reach` DCE for
    `--entry library` callers.
- **Pinned `entaxis-host` at `a2cb8c00daf99aa4c3aa29cdb746093fe722c4d5`:**
  - Hardened `allowedHosts`/`allowedOrigins` CSRF protection (RFC 9112 duplicate `Host` `400`,
    absolute-target authority, `Sec-Fetch-Site: cross-site` and duplicate `Origin` `403`).
  - Live runtime hot-reload in `entaxis-host-run supervise --watch` + `SIGHUP` (SHA-256 watching
    of `--bindings`, `<module.wasm>`, and extra paths, graceful `SIGTERM` drain, and bad-config
    `78` pause-and-recover).

## Verification

- Built reproducibly from private `entaxis/spec` tag `v0.4.4` on Linux x86-64 musl.
- Zero private-text findings across binary, docs, examples, and notices.
- Archive SHA-256 recorded in `entaxis-spec-0.4.4-x86_64-unknown-linux-musl.tar.gz.sha256` and
  `README.md`.

- Archive SHA-256: `5c9dc8c747ee7db02ea19bc8206e4e55298fa1d45e51a690101d7ee1df96d554`
