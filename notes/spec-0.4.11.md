# Entaxis Spec 0.4.11 for Linux x86-64

`spec` now ships the full static Linux x86-64 CLI (default features), including `check`, `test`,
`model`, `sim`, `fmt`, `routes`, `explore`, `measure`, `install`, `read`, and `build`
(`--target cir/wasi-wasm32`, `--target rust`, `--compose`, `--helm`, `--oci`, `--member`, and
writer plugins). Public repositories and CI workflows can download and SHA-256-verify the static
binary directly without private repository access.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.11/entaxis-spec-0.4.11-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.11/entaxis-spec-0.4.11-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.11-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.11-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.11-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.10

- **Full static Linux x86-64 CLI published directly (`spec-v0.4.11`):**
  - Ships default `full` features in the reproducible static musl release archive, enabling `spec test`, `spec build --target cir/wasi-wasm32`, `spec build --target rust`, `spec routes`, `spec explore`, `spec measure`, `spec fmt`, and writer plugins directly from the SHA-256-verified release tarball.
  - Portable `close_range(2)` Linux syscall wrapper in `spec-agentic` for clean static musl builds.
- **Confined HTTP/WS service host primitives (`#52g`):**
  - Admitted `confine { env, secrets }` alongside `listen`/`connect`, plus `env`, `wall_ns`, `random_bytes`, `param_value`, and `caller_verify` on HTTP/WS served Wasm services (`boundary-http` gateways and inbound WebSocket services).
- **Read-only keyed queries never allocate or persist part members:**
  - Both `spec-sim` and `spec-lower` discard transiently instantiated keyed part members immediately after an `answered` read-only query, keeping dormant keyed collections empty across read checks and supporting rollback-safe persistence (`adr-0421`).

## Checksums

```text
d876474b9ca3f9b16c0bee4b7ae4ad899309d18f  compiler
9c8d2506ecc2f41e61c6dc530bc6d94108021123e8d14dd376598ee0804db591  bin/spec
d0b7daa388f07694e7a0fe4f4d0b93b2d759f559ef530fb6be187f159885dda0  entaxis-spec-0.4.11-x86_64-unknown-linux-musl.tar.gz
```
