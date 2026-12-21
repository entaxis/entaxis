# Entaxis Spec 0.1.0-preview.1 for Linux x86-64

Check a model, inspect its declarations and simulate a scenario locally
with the first Rust preview. The archive includes a three-step seat reservation
example. Use a fresh directory to keep the preview separate from existing tools.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.1.0-preview.1/entaxis-spec-0.1.0-preview.1-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.1.0-preview.1/entaxis-spec-0.1.0-preview.1-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.1.0-preview.1-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.1.0-preview.1-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.1.0-preview.1-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Preview scope

- Use trusted `systems 2` and `spec 0.3` sources. Only standard declarations are built in.
- Use source files for simulation. The version 2 model export is a draft for inspection.
- Generic systems check the input types of each instance. Supply any secret
  value in a local test file. The CLI rejects secret inputs on the command line.
- Builds, deployment, external libraries, plugins and the catalog are outside this preview.
- Entaxis 0.7.5 remains the stable release for `entaxis:systems/1`.

The preview artifacts are licensed under Apache License 2.0. The archive includes
the license and third-party notices. The compiler source remains private.

## Archive SHA-256

```text
ed6d97a6f33d219e82e0c14676b30b696c3f0dbfa62ae081a338217b44848bbc  entaxis-spec-0.1.0-preview.1-x86_64-unknown-linux-musl.tar.gz
```
