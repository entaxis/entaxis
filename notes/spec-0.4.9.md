# Entaxis Spec 0.4.9 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.9/entaxis-spec-0.4.9-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.9/entaxis-spec-0.4.9-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.9-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.9-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.9-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.8

- **Typed external simulation bindings, counterfactual measures, and full state timelines (`#9`, `#63`, `#64`):**
  - `spec sim --member` adds repeatable `--param NAME=JSON|@PATH|@-` (root system params and `<part>.<param>` child overrides) and `--bind-input FN=JSON|@PATH|@-` (bodyless zero-arg data-input functions) supporting JSON, JSONL, YAML/YML (via Spec's canonical `parse_document`), UTF-8 text, and ephemeral `@-` stdin on both cached `spec-model/2` JSON and direct `.spec` sources.
  - Deep closed-struct field validation, fail-closed unknown types, duplicate `--param` rejection, bodyless-only `--bind-input`, and complete secret/input redaction in error diagnostics (never echoing rejected values or unknown input field names).
  - `--measures` outputs typed computed measure readings on `spec sim --member` (preserving completed readings when a final `expect` expression raises a runtime error while retaining failure diagnostics and nonzero exit status).
  - `--timeline` emits the full typed state timeline (`given`, post-auto `initial` + `initial_lines`, per-step `steps`, `final_state`, optional `measures`, and `failures`), including `#[auto]` schedules and clocked `at` steps.
- **Deterministic multi-core exploration, trace elision, and live `--case-timeout-ms` enforcement (`#61`):**
  - Added `Sim::set_explore_mode(true)` eliding discarded canonical trace formatting during BFS, automatic 8-core deterministic BFS parallelism when `--jobs` is omitted (preserved in the main property lane), and intra-level `deadline` checks in `graph::build` so `--case-timeout-ms` aborts cleanly at the deadline with structured `--json` failure output.
- **Inherited property recovery and sim/CIR caller parity (`#16`, `#65`):**
  - `spec test` / `spec test --list` now retain inherited `Kind::Property` cases on error-free systems inside partially refused units (`refused.rs::told`).
  - Restored `data.guard = "caller: absent"` on non-served scenario unauthenticated refusals (`!layout.served`) for byte-identical `spec sim --v2` == `spec run --target cir` trace parity while keeping served HTTP APIs strictly free of auth guard text.


## Checksums

```text
e037dfa436f52387d3219164bab68f687ff75f3c  compiler
7c45deae476450eefd31c1b7f69ff91a399884cc9d4ec02305f6c049c1b2812c  bin/spec
95b0310db81c1fd290dd7b2cbdad1e21ed3f3da57d4f22c986d7a47c5d992aed  entaxis-spec-0.4.9-x86_64-unknown-linux-musl.tar.gz
```
