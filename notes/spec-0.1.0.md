# Entaxis Spec 0.1.0 for Linux x86-64

The first stable release of the `spec` command line. It checks a model, prints its
declarations and simulates a scenario on your computer. The archive includes a three-step
seat reservation example.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.1.0/entaxis-spec-0.1.0-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.1.0/entaxis-spec-0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.1.0-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.1.0-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Changes since 0.1.0-preview.1

- The step number in a failed expectation is the number the trace shows, counted from 1.
- A file without a language line, or with an unknown version, is answered with the versions
  this release reads.
- The help lists only what this release runs.
- An `if` or a `default` with one branch of an unknown type has the type `Any`. The preview took
  the type of the other branch and missed a wrong use of the result.
- The archive holds the notices of every part of the Rust standard library, of LLVM libunwind
  and of musl.

## Scope

- Sources are `systems 2` and `spec 0.3` files you trust. `spec 0.1` files are read as before.
  Only the standard declarations are built in.
- The version 2 model export is a draft and may change between releases. Keep your sources.
- A secret value comes from a local test file. The CLI rejects it on the command line.
- Builds, deployment, external libraries, plugins and the catalog are not in this release.
- Entaxis 0.7.5 stays the release for `entaxis:systems/1` and is the one marked latest.

## Forms of `systems 2` that this release refuses

`check` names each of these forms at its place in the source. A declaration that no system
reaches gets the warning `unreached` when the files form one unit.

- Realization: `primitive`, `remote`.
- Consumption: `consumable`, `#[consumes]`, `#[on_behalf_of]`, the members `work`, `costs`,
  `consumes` and `capacity` of a system, a budget, and a read such as `measures["cost.total"]`.
- Measures: a `measure` member of a system. Write an instance of `std::measure::Measure`.
- Composition and calls: `composition` read as a value, `#[call]` on a step, the envelope of a
  call (`actor`, `on_behalf_of`, `reason`, `corr`), `valid_when`.
- Continuous time: `#[coupling]` on a link, `#[zeno]`, and an automatic operation whose guard
  needs a moment inside a step.
- Runs that compare: an objective, `#[outside]`.
- Parameters: `#[choices]` on a parameter that is a list.
- Scenarios: a step that expects the refusal `shape` and gives a field the event does not declare.

## License

The released artifacts are licensed under Apache License 2.0. The archive includes the license
and third-party notices. The compiler source is not published.

## Compiler revision and archive SHA-256

```text
02165911a0a83ac0aa54dadad5733fad4d2f4143  compiler
028365a36b3736d8fdcfb576ab98e4fe4aea1fadcf94800b5d31ae79b0e78b65  entaxis-spec-0.1.0-x86_64-unknown-linux-musl.tar.gz
```
