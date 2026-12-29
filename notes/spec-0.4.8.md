# Entaxis Spec 0.4.8 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.8/entaxis-spec-0.4.8-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.8/entaxis-spec-0.4.8-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.8-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.8-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.8-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.7

- **Declarative two-phase persistence schema evolution & rollback compatibility (`Api.persist_compat`, `adr-0421`, `#58`):**
  - Added `std::build::PersistCompat` and `Api.persist_compat` supporting strict element-by-element validation of narrowed container/struct types (`accept_shape`, including closed-struct extra-field rejection) and strict value validation of retired boolean parameters (`retired_param` + `require_bool`, refusing any other value with exit 78).
  - Supports opt-in rollback-window wire compatibility (`write_shape` coercing records to plain maps with prior `fieldShapes` digest, and `write_compat_shape` + `omit_write_param` with runtime write assertions) so an unchanged previous binary can roll back cleanly over both fresh and post-update records without manual migration scripts.
  - Enforces unconditional `persist_compat` validation on same-version restarts while compatibility rules are active.
- **Native Helm v2 chart generation (`spec build --helm`, `#60`):**
  - Added `spec build --helm [PATH]... [--placement <SYSTEM>] [--out <DIR>]`, symmetric twin of `spec build --compose`, rendering deterministic hardened Helm charts (`Chart.yaml`, `values.yaml`, `templates/deployment.yaml`, `templates/service.yaml`, `templates/configmap.yaml`) directly from checked `systems 2` placement declarations with zero simulation dependency.
- **State-space exploration performance acceleration (`#61`):**
  - Zero-allocation `ident`/`key` state keying with pre-indexed `KeptIndex` cone lookups and sorted fast-paths for maps/records.
  - Precomputed static `Command` lists for `explore.inputs` operations, non-host `runs()` fast-path, zero-clone refused-transition dropping, and equal-`max_ms` state-graph sharing in `decide_all`, preserving 100% exhaustive bounds, states, properties, and counterexample identities.


## Checksums

```text
f316ae3d224abde584df1d92d0ec9574d7abc698  compiler
e78fd78988f7ea82f2f88c8648b43d648fb0b54ef91478d449c53b6b7d10ba35  bin/spec
7a34e2a0d2b1894a27105c16e64ea403b4b8cca427109f4de019c08617a1abe0  entaxis-spec-0.4.8-x86_64-unknown-linux-musl.tar.gz
```
