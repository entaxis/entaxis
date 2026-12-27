# Entaxis Spec 0.4.0 for Linux x86-64

`spec` checks a model, prints its declarations, simulates a scenario, installs packages, and reads
and builds with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.0/entaxis-spec-0.4.0-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.0/entaxis-spec-0.4.0-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.0-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.0-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.0-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.3.0

- A stored record nested deeper than 64 levels stops the start, before and after.
- A JSON document from outside deeper than 64 levels is a run error by name.
- A host that writes into a list it got from a library changes the library's values.
- A program that built before can be refused for a rule of a payload, and a unit with a struct of its
  own named `List`, `Set`, `Stream`, `Map` or `Option` builds now.
- A program releases each description it has received (`sip_release`), or that stream goes silent
  after some hundred calls.
- `require answer.failure == ""` behind a call that a linked program makes by itself ends the program
  with all its calls at the first failure.
- A program that lists `telephone-event` by habit is refused for a phone without it from
  `entaxis.model/10` on.
- Written Go takes about 3 times the bytes for a change of a map.
- Linked native SIP programs support calls apart over TLS and health reporting.

## Scope notes

- Calls with keys in the call description are not part of this release.

## License

The released artifacts are licensed under Apache License 2.0. The archive includes the license
and third-party notices. The compiler source is not published.

## Compiler revision and archive SHA-256

```text
56c54fd4dffd3b6d483fd4fe20766fa161df4dea  compiler
a175186d4095d5774acf7a3b993f006baa621235a7bc9e47632b2e04fdacbde9  entaxis-spec-0.4.0-x86_64-unknown-linux-musl.tar.gz
```
