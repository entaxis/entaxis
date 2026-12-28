# Entaxis Spec 0.4.1 for Linux x86-64

`spec` checks a model, prints its declarations, simulates a scenario, installs packages, and reads
and builds with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.1/entaxis-spec-0.4.1-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.1/entaxis-spec-0.4.1-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.1-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.1-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.1-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.0

- Route declarations support answer members in use (`route-members`).
- Inherited properties are judged on child systems, excluding `#[kind(example)]` fixtures.
- Fixed plugin documentation generator reference resolution (`docs/known-defects.md`).
- Consolidated core `cir` IR crates into the workspace with zero external `cir` repository dependency.

## Scope notes

- Calls with keys in the call description are not part of this release.

## License

The released artifacts are licensed under Apache License 2.0. The archive includes the license
and third-party notices. The compiler source is not published.

## Compiler revision and archive SHA-256

```text
3bf4276c76ea41854f7e3a4f4bef437b142f8358  compiler
09003d42842c57dfd3e3fec63cb4c6000ef8f860f407afd24f8b366e56d614fd  entaxis-spec-0.4.1-x86_64-unknown-linux-musl.tar.gz
```
