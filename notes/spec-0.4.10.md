# Entaxis Spec 0.4.10 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.10/entaxis-spec-0.4.10-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.10/entaxis-spec-0.4.10-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.10-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.10-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.10-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.9

- **Pure-Rust zero-import WebAssembly browser simulator (`crates/sim-web`, `#10b`, `#10e`–`#10h`, `#64b`):**
  - `spec-sim-web` builds cleanly to standalone `wasm32-unknown-unknown` with zero host imports (`WebAssembly.Module.imports(mod) === []`), 16 MiB shadow stack for large deeply nested `spec-model/2` models, and a zero-dependency ES module Web Worker loader (`spec-sim-web.js`).
  - Full `Timeline` / `v2::web` / `spec sim --member --timeline` contract exposing explicit step `kind` (`command | query | bind | clock`), `op`, evaluated `input`, `bound`, `accepted` (including `Answered`), `refusal`, scalar and multi-field/single-field record `result`, `initial_t` / per-step `t` / `final_t`, separated emitted `{t, from, event, data}` events (`initial_events`, per-step `emitted`, `final_events`), trace `lines`, per-step `expectations` (`[{expr, passed, message}]`), relative `wait` / `dt` session advances, and `describe_system` (checked controls, recursive typed input defaults, visible non-`#[breaks]` scenarios, and measures).
- **Deterministic offline OCI Image Layout v1 (`spec build --oci`, `#50`, `#50b`, `#50c`):**
  - Pure-Rust deterministic POSIX ustar OCI Image Layout v1 writer preserving executable/data POSIX file modes (`0555`/`0644`), `--user`, `--workdir`, `--entrypoint`, `--env`, and declarative `std::build::OciImage` (`--model` / `.spec`) with explicit `files` allowlist and fail-closed `sha256` digest verification.
- **Inbound RFC 6455 WebSocket (`entaxis-wasm/18`), HTTP/WS confinement, and member builds (`#52b`–`#52f`):**
  - Pinned `entaxis-host@6072f28d` (`entaxis-wasm/18`: `ws_upgrade`, `ws_send`, `ws_recv`, `ws_close` over `LocalHttpIn` with subprotocol negotiation and HTTP rejection preserving pending exchanges) and lowered all four primitives alongside `boundary-http::http_listen`, `http_try_receive`, `http_answer`, `http_request_start`, and `http_request_take`.
  - Admitted `confine { listen, connect }` on HTTP/WS served Wasm services, per-request `Secret?` `authorization` / `forward_authorization: true` forwarding to granted `HttpOut` services strictly across the FFI boundary, and inbound `exchange` deferral across async `http_request_start` → `http_request_take` verification.
  - Added `spec build --member <System>/<scenario>` compiling checked `systems 2` member scenarios (with nested constant literal evaluation and fail-closed rejection of unlowered loop/guard clauses) to standalone targets.
- **Recursive `json` leaf validation and key-order preservation in simulation bindings (`#9e`, `#9f`):**
  - `spec sim --param` and `--bind-input` validate recursive `systems 2` `json` leaves (depth <= 64, finite numbers, string keys, secret rejection) and preserve exact source JSON/JSONL object key insertion order recursively while rejecting duplicate keys.

## Checksums

```text
3c254b58358f42b62103783ee5042b55671db281  compiler
565475a8d0fae3ac3ee6be87848f8d2ac6d0a4e82f5ebf176cff8804379b16e7  bin/spec
15e89ed9ad4c779bb4456526f1039e7bc1375886f2e3540e527438470dc35a7e  entaxis-spec-0.4.10-x86_64-unknown-linux-musl.tar.gz
```
