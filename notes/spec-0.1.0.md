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
- The archive holds the notices of every part of the Rust standard library, of LLVM libunwind
  and of musl.

## Scope

- Sources are `systems 2` and `spec 0.3` files you trust. `spec 0.1` files are read as before.
  Only the standard declarations are built in.
- The version 2 model export is a draft and may change between releases. Keep your sources.
- A secret value comes from a local test file. The CLI rejects it on the command line.
- Builds, deployment, external libraries, plugins and the catalog are not in this release.
- Entaxis 0.7.5 stays the release for `entaxis:systems/1` and is the one marked latest.

The released artifacts are licensed under Apache License 2.0. The archive includes the license
and third-party notices. The compiler source is not published.

## Compiler revision and archive SHA-256

```text
OPEN-RELEASE-COMMIT  compiler
OPEN-ARCHIVE-DIGEST  entaxis-spec-0.1.0-x86_64-unknown-linux-musl.tar.gz
```
