# Entaxis Spec 0.4.2 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.2/entaxis-spec-0.4.2-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.2/entaxis-spec-0.4.2-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.2-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.2-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.2-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.1

- Split caller-binding model declarations: `#[caller(Claims)]` on systems, `#[public]` and
  `#[from_caller({ ... })]` on operations, typed `caller.*` reads, scenario step `caller` and
  `flaw(...)` clauses, and `unauthenticated` enforcement before `not-granted`.
- `spec sim --member <System>/<scenario> --final-state` prints one typed JSON document of final
  state including untouched defaults.
- Added `#[on_missing]` for keyed-part operations and fixed keyed-part `carry`, decimal text
  inputs, `#[allocate]` prefix constraints, decimal-text equality parity, and caller-before-key
  refusal ordering.
- Added EdDSA signing/verification and RS256 verification in the simulator, plus fixes for
  inherited violated properties and inherited start-outside scenarios.
- Added built-in build metrics in `build.json` (`--explain`) and unconditional dead-runtime
  pruning during lowering.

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
3166d7849da8f89dda424ff199f274e35557b99d  compiler
c555074be6cf36079187be1078b4fbaf7a5ef9a2f6e3cf0c9c5314ea77f7cf15  entaxis-spec-0.4.2-x86_64-unknown-linux-musl.tar.gz
```
